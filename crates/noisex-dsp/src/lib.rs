#![forbid(unsafe_code)]

pub mod denoiser;
pub mod filters;
pub mod metrics;

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

pub use denoiser::{DenoiserStage, EcoDenoiserStage};
pub use filters::{
    sanitize_dsp_params, sanitize_sample, HighPassFilter, SoftLimiter, VadNoiseGate,
    DENORMAL_FLUSH_THRESHOLD, HARD_PEAK_CEILING_LINEAR,
};
pub use metrics::{
    compute_frame_metrics, dbfs_to_linear, downmix_to_mono, linear_to_dbfs, peak_dbfs, rms_dbfs,
    SILENCE_FLOOR_DBFS, SILENCE_FLOOR_LINEAR,
};

/// Canonical internal DSP engine sample rate (`48,000 Hz`).
pub const INTERNAL_DSP_SAMPLE_RATE_HZ: u32 = 48_000;

/// Canonical 10 ms frame size at 48 kHz (`480` samples).
pub const FRAME_SAMPLES_48K: usize = 480;

/// Returns the canonical crate boundary identifier for workspace DAG verification.
pub const fn crate_boundary_id() -> &'static str {
    "noisex-dsp"
}

/// User-selected neural voice-isolation profile (`ADR-003`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DenoiserProfile {
    /// Ultra-low CPU pure-Rust RNNoise (`nnnoiseless`), 10 ms frame.
    #[default]
    Eco,
    /// Maximum stationary and transient isolation (`DeepFilterNet3` via `tract-onnx`).
    Max,
}

/// Lock-free atomic IEEE-754 `f32` cell for wait-free real-time parameter & meter updates (`DR-005`).
#[derive(Debug)]
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    /// Creates a new atomic float initialized to `val`.
    pub const fn new(val: f32) -> Self {
        Self(AtomicU32::new(val.to_bits()))
    }

    /// Stores `val` atomically with `Ordering::Relaxed`.
    #[inline]
    pub fn store(&self, val: f32) {
        self.0.store(val.to_bits(), Ordering::Relaxed);
    }

    /// Loads the current float value atomically with `Ordering::Relaxed`.
    #[inline]
    pub fn load(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

impl Default for AtomicF32 {
    fn default() -> Self {
        Self::new(0.0)
    }
}

/// Snapshot of DSP parameters sanitized per `DR-007`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DspParamsSnapshot {
    pub profile: DenoiserProfile,
    pub bypass: bool,
    pub suppression_strength: f32,
    pub hpf_enabled: bool,
    pub hpf_cutoff_hz: f32,
    pub vad_gate_enabled: bool,
    pub vad_gate_threshold_dbfs: f32,
    pub limiter_ceiling_dbfs: f32,
}

impl Default for DspParamsSnapshot {
    fn default() -> Self {
        Self {
            profile: DenoiserProfile::Eco,
            bypass: false,
            suppression_strength: 0.85,
            hpf_enabled: true,
            hpf_cutoff_hz: 80.0,
            vad_gate_enabled: true,
            vad_gate_threshold_dbfs: -50.0,
            limiter_ceiling_dbfs: -0.5,
        }
    }
}

/// Shared wait-free parameter block mutated by control thread and read by MMCSS DSP workers (`DR-005`).
#[derive(Debug)]
pub struct AtomicDspParams {
    pub profile_is_max: AtomicBool,
    pub bypass: AtomicBool,
    pub strength: AtomicF32,
    pub hpf_enabled: AtomicBool,
    pub hpf_cutoff_hz: AtomicF32,
    pub vad_gate_enabled: AtomicBool,
    pub vad_gate_threshold_dbfs: AtomicF32,
    pub limiter_ceiling_dbfs: AtomicF32,
}

impl Default for AtomicDspParams {
    fn default() -> Self {
        let snap = DspParamsSnapshot::default();
        Self {
            profile_is_max: AtomicBool::new(matches!(snap.profile, DenoiserProfile::Max)),
            bypass: AtomicBool::new(snap.bypass),
            strength: AtomicF32::new(snap.suppression_strength),
            hpf_enabled: AtomicBool::new(snap.hpf_enabled),
            hpf_cutoff_hz: AtomicF32::new(snap.hpf_cutoff_hz),
            vad_gate_enabled: AtomicBool::new(snap.vad_gate_enabled),
            vad_gate_threshold_dbfs: AtomicF32::new(snap.vad_gate_threshold_dbfs),
            limiter_ceiling_dbfs: AtomicF32::new(snap.limiter_ceiling_dbfs),
        }
    }
}

impl AtomicDspParams {
    /// Captures a consistent wait-free parameter snapshot sanitized per `DR-007`.
    #[inline]
    pub fn snapshot(&self) -> DspParamsSnapshot {
        sanitize_dsp_params(DspParamsSnapshot {
            profile: if self.profile_is_max.load(Ordering::Relaxed) {
                DenoiserProfile::Max
            } else {
                DenoiserProfile::Eco
            },
            bypass: self.bypass.load(Ordering::Relaxed),
            suppression_strength: self.strength.load(),
            hpf_enabled: self.hpf_enabled.load(Ordering::Relaxed),
            hpf_cutoff_hz: self.hpf_cutoff_hz.load(),
            vad_gate_enabled: self.vad_gate_enabled.load(Ordering::Relaxed),
            vad_gate_threshold_dbfs: self.vad_gate_threshold_dbfs.load(),
            limiter_ceiling_dbfs: self.limiter_ceiling_dbfs.load(),
        })
    }
}

/// Per-frame audio level metrics (`CR-002`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioMetrics {
    pub input_rms_dbfs: f32,
    pub output_rms_dbfs: f32,
    pub attenuation_db: f32,
    pub peak_dbfs: f32,
    pub vad_speech_prob: f32,
}

impl Default for AudioMetrics {
    fn default() -> Self {
        Self {
            input_rms_dbfs: -96.0,
            output_rms_dbfs: -96.0,
            attenuation_db: 0.0,
            peak_dbfs: -96.0,
            vad_speech_prob: 0.0,
        }
    }
}

/// 48 kHz Hybrid DSP Chain (`80 Hz HPF -> Neural Denoiser -> VAD Gate -> Soft Limiter`).
/// Full `Max` (`DeepFilterNet3`), `CR-003` wet/dry delay line, and `5 ms` Bypass crossfade land in `TASK-007`.
pub struct DspChain {
    params: Arc<AtomicDspParams>,
    hpf: HighPassFilter,
    eco: EcoDenoiserStage,
    gate: VadNoiseGate,
    limiter: SoftLimiter,
    raw_in_copy: [f32; FRAME_SAMPLES_48K],
}

impl DspChain {
    /// Constructs a pre-allocated 48 kHz DSP chain reading from `params`.
    pub fn new(params: Arc<AtomicDspParams>) -> Self {
        let snap = params.snapshot();
        Self {
            params,
            hpf: HighPassFilter::new_48k(snap.hpf_cutoff_hz),
            eco: EcoDenoiserStage::new(),
            gate: VadNoiseGate::new_48k(snap.vad_gate_threshold_dbfs),
            limiter: SoftLimiter::new(snap.limiter_ceiling_dbfs),
            raw_in_copy: [0.0; FRAME_SAMPLES_48K],
        }
    }

    /// Pre-warms thread-local FFT buffers on the audio worker thread before real-time processing (`DR-005`).
    pub fn warm_up_current_thread(&mut self) {
        self.eco.warm_up_current_thread();
    }

    /// Processes a single 10 ms (`480`-sample) 48 kHz frame in-place (`DR-005`, `DR-007`).
    pub fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> AudioMetrics {
        for (dst, &src) in self.raw_in_copy.iter_mut().zip(frame.iter()) {
            *dst = sanitize_sample(src);
        }

        let snap = self.params.snapshot();
        if snap.bypass {
            self.limiter.set_ceiling_dbfs(snap.limiter_ceiling_dbfs);
            self.limiter.process_in_place(frame);
            return compute_frame_metrics(&self.raw_in_copy, frame, 0.0);
        }

        if snap.hpf_enabled {
            self.hpf.set_cutoff_hz(snap.hpf_cutoff_hz);
            self.hpf.process_in_place(frame);
        }

        let vad_prob = self.eco.process_frame_48k(frame);

        if snap.vad_gate_enabled {
            self.gate.set_threshold_dbfs(snap.vad_gate_threshold_dbfs);
            self.gate.process_in_place(frame);
        }

        self.limiter.set_ceiling_dbfs(snap.limiter_ceiling_dbfs);
        self.limiter.process_in_place(frame);

        compute_frame_metrics(&self.raw_in_copy, frame, vad_prob)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsp_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-dsp");
    }
}
