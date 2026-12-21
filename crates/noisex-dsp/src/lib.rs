#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use serde::{Deserialize, Serialize};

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
    /// Maximum stationary and transient isolation (`DeepFilterNet3_ll` via `tract-onnx`).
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
    /// Captures a consistent wait-free parameter snapshot at the top of a 10 ms DSP frame.
    #[inline]
    pub fn snapshot(&self) -> DspParamsSnapshot {
        DspParamsSnapshot {
            profile: if self.profile_is_max.load(Ordering::Relaxed) {
                DenoiserProfile::Max
            } else {
                DenoiserProfile::Eco
            },
            bypass: self.bypass.load(Ordering::Relaxed),
            suppression_strength: self.strength.load().clamp(0.0, 1.0),
            hpf_enabled: self.hpf_enabled.load(Ordering::Relaxed),
            hpf_cutoff_hz: self.hpf_cutoff_hz.load().clamp(60.0, 120.0),
            vad_gate_enabled: self.vad_gate_enabled.load(Ordering::Relaxed),
            vad_gate_threshold_dbfs: self.vad_gate_threshold_dbfs.load().clamp(-70.0, -20.0),
            limiter_ceiling_dbfs: self.limiter_ceiling_dbfs.load().clamp(-6.0, -0.1),
        }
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

/// Zero-allocation 48 kHz neural/spectral denoiser contract (`ADR-003`, `DR-005`).
pub trait DenoiserStage: Send {
    /// Processes 480 mono 48 kHz normalized `f32` samples in-place with zero heap allocations.
    /// Returns voice activity probability in `[0.0, 1.0]`.
    fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> f32;

    /// Exact algorithmic lookahead delay in 48 kHz samples for `CR-003` dry alignment.
    fn latency_samples(&self) -> usize;

    /// Resets recurrent and overlap-add state buffers on stream restart or profile switch.
    fn reset(&mut self);
}

/// 48 kHz Hybrid DSP Chain (`80 Hz HPF -> Neural Denoiser + CR-003 -> VAD Gate -> Soft Limiter`).
/// Full classical and neural stages are populated in `TASK-006` and `TASK-007`.
pub struct DspChain {
    params: std::sync::Arc<AtomicDspParams>,
}

impl DspChain {
    /// Constructs a pre-allocated 48 kHz DSP chain reading from `params`.
    pub fn new(params: std::sync::Arc<AtomicDspParams>) -> Self {
        Self { params }
    }

    /// Processes a single 10 ms (`480`-sample) 48 kHz frame in-place (`DR-005`, `DR-007`).
    pub fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> AudioMetrics {
        let _snap = self.params.snapshot();
        for sample in frame.iter_mut() {
            if !sample.is_finite() || sample.abs() < 1.0e-30 {
                *sample = 0.0;
            } else {
                *sample = sample.clamp(-0.98855, 0.98855);
            }
        }
        AudioMetrics::default()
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
