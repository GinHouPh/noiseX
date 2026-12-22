use std::sync::Arc;

use crate::denoiser::{DenoiserStage, EcoDenoiserStage};
use crate::dfnet3::MaxDenoiserStage;
use crate::filters::{sanitize_sample, HighPassFilter, SoftLimiter, VadNoiseGate};
use crate::metrics::compute_frame_metrics;
use crate::{AtomicDspParams, AudioMetrics, DenoiserProfile, FRAME_SAMPLES_48K};

/// Power-of-two delay-line ring capacity (`2048` samples >= `960` max latency) for `CR-003` and Bypass alignment.
const DELAY_RING_LEN: usize = 2048;
const DELAY_RING_MASK: usize = DELAY_RING_LEN - 1;

/// `5.0 ms` crossfade duration at 48 kHz (`240` samples) for click-free Bypass and Profile switches (`US-001`, `US-002`).
const CROSSFADE_SAMPLES_48K: f32 = 240.0;
const CROSSFADE_STEP: f32 = 1.0 / CROSSFADE_SAMPLES_48K;

/// 48 kHz Hybrid DSP Chain (`80 Hz HPF -> Eco/Max Neural Denoiser + CR-003 Wet/Dry Blend -> VAD Gate -> Soft Limiter`).
///
/// Pre-allocates both `Eco` (`480`-sample delay) and `Max` (`960`-sample delay) stages so mid-call
/// profile switching, `Suppression Strength` sweeps, and `5 ms` Bypass crossfades execute with
/// **zero heap allocations** (`DR-005`, `NFR-006`).
pub struct DspChain {
    params: Arc<AtomicDspParams>,
    hpf: HighPassFilter,
    eco: EcoDenoiserStage,
    max: MaxDenoiserStage,
    gate: VadNoiseGate,
    limiter: SoftLimiter,
    raw_delay_ring: [f32; DELAY_RING_LEN],
    dry_post_hpf_ring: [f32; DELAY_RING_LEN],
    ring_write_pos: usize,
    raw_in_copy: [f32; FRAME_SAMPLES_48K],
    eco_frame_buf: [f32; FRAME_SAMPLES_48K],
    max_frame_buf: [f32; FRAME_SAMPLES_48K],
    bypass_mix: f32,
    max_profile_mix: f32,
}

impl DspChain {
    /// Constructs and pre-warms a 48 kHz `DspChain` bound to shared wait-free `params`.
    pub fn new(params: Arc<AtomicDspParams>) -> Self {
        let snap = params.snapshot();
        let bypass_mix = if snap.bypass { 1.0 } else { 0.0 };
        let max_profile_mix = if matches!(snap.profile, DenoiserProfile::Max) {
            1.0
        } else {
            0.0
        };
        Self {
            params,
            hpf: HighPassFilter::new_48k(snap.hpf_cutoff_hz),
            eco: EcoDenoiserStage::new(),
            max: MaxDenoiserStage::new(),
            gate: VadNoiseGate::new_48k(snap.vad_gate_threshold_dbfs),
            limiter: SoftLimiter::new(snap.limiter_ceiling_dbfs),
            raw_delay_ring: [0.0; DELAY_RING_LEN],
            dry_post_hpf_ring: [0.0; DELAY_RING_LEN],
            ring_write_pos: 0,
            raw_in_copy: [0.0; FRAME_SAMPLES_48K],
            eco_frame_buf: [0.0; FRAME_SAMPLES_48K],
            max_frame_buf: [0.0; FRAME_SAMPLES_48K],
            bypass_mix,
            max_profile_mix,
        }
    }

    /// Pre-warms thread-local FFT buffers on the calling MMCSS worker thread before streaming (`DR-005`).
    pub fn warm_up_current_thread(&mut self) {
        self.eco.warm_up_current_thread();
        self.max.warm_up_current_thread();
    }

    /// Returns the exact algorithmic lookahead/STFT delay in 48 kHz samples of the currently selected profile.
    #[inline]
    pub fn active_latency_samples(&self) -> usize {
        match self.params.snapshot().profile {
            DenoiserProfile::Eco => self.eco.latency_samples(),
            DenoiserProfile::Max => self.max.latency_samples(),
        }
    }

    /// Resets all filter, denoiser, gate, and delay-line states to silence with zero allocations.
    pub fn reset(&mut self) {
        let snap = self.params.snapshot();
        self.hpf.reset();
        self.eco.reset();
        self.max.reset();
        self.gate.reset();
        self.raw_delay_ring.fill(0.0);
        self.dry_post_hpf_ring.fill(0.0);
        self.ring_write_pos = 0;
        self.bypass_mix = if snap.bypass { 1.0 } else { 0.0 };
        self.max_profile_mix = if matches!(snap.profile, DenoiserProfile::Max) {
            1.0
        } else {
            0.0
        };
    }

    /// Processes one 10 ms (`480`-sample) 48 kHz mono frame in-place with zero heap allocations (`DR-005`).
    pub fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> AudioMetrics {
        let snap = self.params.snapshot();
        let target_bypass = if snap.bypass { 1.0_f32 } else { 0.0_f32 };
        let target_max_mix = if matches!(snap.profile, DenoiserProfile::Max) {
            1.0_f32
        } else {
            0.0_f32
        };

        // 1. Sanitize raw input (`DR-007`) and copy for pre-DSP metering.
        for (dst, src) in self.raw_in_copy.iter_mut().zip(frame.iter_mut()) {
            let clean = sanitize_sample(*src);
            *src = clean;
            *dst = clean;
        }

        // 2. Optional 80 Hz High-Pass Filter (`US-002`).
        if snap.hpf_enabled {
            self.hpf.set_cutoff_hz(snap.hpf_cutoff_hz);
            self.hpf.process_in_place(frame);
        }

        // 3. Determine which neural stages must advance this frame:
        // Run only the active profile in steady state (`RTF <= 0.05`); run both during the 5 ms hot-swap crossfade.
        let need_eco = target_max_mix < 1.0 || self.max_profile_mix < 1.0;
        let need_max = target_max_mix > 0.0 || self.max_profile_mix > 0.0;

        let mut vad_eco = 0.0_f32;
        let mut vad_max = 0.0_f32;

        if need_eco {
            self.eco_frame_buf.copy_from_slice(frame);
            vad_eco = self.eco.process_frame_48k(&mut self.eco_frame_buf);
        }
        if need_max {
            self.max_frame_buf.copy_from_slice(frame);
            vad_max = self.max.process_frame_48k(&mut self.max_frame_buf);
        }

        let eco_delay = self.eco.latency_samples();
        let max_delay = self.max.latency_samples();
        let strength = snap.suppression_strength;

        // 4. Sample-accurate CR-003 delay-aligned wet/dry blend + 5 ms profile & bypass crossfades.
        let mut aligned_raw_for_metrics = [0.0_f32; FRAME_SAMPLES_48K];
        for i in 0..FRAME_SAMPLES_48K {
            let wpos = self.ring_write_pos;
            self.raw_delay_ring[wpos] = self.raw_in_copy[i];
            self.dry_post_hpf_ring[wpos] = frame[i];

            // Advance 5 ms smooth linear ramps.
            if (self.max_profile_mix - target_max_mix).abs() <= CROSSFADE_STEP {
                self.max_profile_mix = target_max_mix;
            } else if self.max_profile_mix < target_max_mix {
                self.max_profile_mix += CROSSFADE_STEP;
            } else {
                self.max_profile_mix -= CROSSFADE_STEP;
            }

            if (self.bypass_mix - target_bypass).abs() <= CROSSFADE_STEP {
                self.bypass_mix = target_bypass;
            } else if self.bypass_mix < target_bypass {
                self.bypass_mix += CROSSFADE_STEP;
            } else {
                self.bypass_mix -= CROSSFADE_STEP;
            }

            let eco_tap = (wpos + DELAY_RING_LEN - eco_delay) & DELAY_RING_MASK;
            let max_tap = (wpos + DELAY_RING_LEN - max_delay) & DELAY_RING_MASK;

            // CR-003: `blended = strength * denoised + (1.0 - strength) * dry_delay_line`
            let eco_wet_dry = if need_eco {
                strength * self.eco_frame_buf[i]
                    + (1.0 - strength) * self.dry_post_hpf_ring[eco_tap]
            } else {
                0.0
            };
            let max_wet_dry = if need_max {
                strength * self.max_frame_buf[i]
                    + (1.0 - strength) * self.dry_post_hpf_ring[max_tap]
            } else {
                0.0
            };

            let pmix = self.max_profile_mix;
            let active_wet = (1.0 - pmix) * eco_wet_dry + pmix * max_wet_dry;
            let active_raw_bypass =
                (1.0 - pmix) * self.raw_delay_ring[eco_tap] + pmix * self.raw_delay_ring[max_tap];

            aligned_raw_for_metrics[i] = active_raw_bypass;
            let bmix = self.bypass_mix;
            frame[i] = sanitize_sample((1.0 - bmix) * active_wet + bmix * active_raw_bypass);

            self.ring_write_pos = (wpos + 1) & DELAY_RING_MASK;
        }

        // 5. Post-neural VAD Noise Gate (skipped when fully bypassed; smoothly blended during crossfade).
        if snap.vad_gate_enabled && self.bypass_mix < 1.0 {
            self.gate.set_threshold_dbfs(snap.vad_gate_threshold_dbfs);
            if self.bypass_mix == 0.0 {
                self.gate.process_in_place(frame);
            } else {
                let mut gated = *frame;
                self.gate.process_in_place(&mut gated);
                let bmix = self.bypass_mix;
                for (dst, &g_val) in frame.iter_mut().zip(gated.iter()) {
                    *dst = sanitize_sample((1.0 - bmix) * g_val + bmix * (*dst));
                }
            }
        }

        // 6. Soft Limiter anti-clipping protection (`DR-007`: always active even at 0% strength or Bypass).
        self.limiter.set_ceiling_dbfs(snap.limiter_ceiling_dbfs);
        self.limiter.process_in_place(frame);

        let vad_prob = (1.0 - self.max_profile_mix) * vad_eco + self.max_profile_mix * vad_max;
        compute_frame_metrics(&aligned_raw_for_metrics, frame, vad_prob)
    }
}
