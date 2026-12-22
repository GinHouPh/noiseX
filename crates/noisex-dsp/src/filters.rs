use biquad::{Biquad, Coefficients, DirectForm1, ToHertz, Type, Q_BUTTERWORTH_F32};

use crate::metrics::{dbfs_to_linear, rms_dbfs};
use crate::{DspParamsSnapshot, FRAME_SAMPLES_48K, INTERNAL_DSP_SAMPLE_RATE_HZ};

/// Subnormal threshold below which floating-point samples are flushed to `0.0` (`DR-007`).
pub const DENORMAL_FLUSH_THRESHOLD: f32 = 1.0e-30;

/// Absolute linear amplitude ceiling corresponding to `-0.1 dBFS` (`10^(-0.1/20) = 0.9885531`, `DR-007`).
pub const HARD_PEAK_CEILING_LINEAR: f32 = 0.988_553_1;

/// Flushes `NaN`, `±Inf`, and subnormal floats (`|x| < 1e-30`) to `0.0` (`DR-007`).
#[inline]
pub fn sanitize_sample(x: f32) -> f32 {
    if !x.is_finite() || x.abs() < DENORMAL_FLUSH_THRESHOLD {
        0.0
    } else {
        x
    }
}

/// Clamps and sanitizes a `DspParamsSnapshot` to `DR-007` canonical bounds.
pub fn sanitize_dsp_params(mut params: DspParamsSnapshot) -> DspParamsSnapshot {
    params.suppression_strength = if params.suppression_strength.is_finite() {
        params.suppression_strength.clamp(0.0, 1.0)
    } else {
        0.85
    };
    params.hpf_cutoff_hz = if params.hpf_cutoff_hz.is_finite() {
        params.hpf_cutoff_hz.clamp(60.0, 120.0)
    } else {
        80.0
    };
    params.vad_gate_threshold_dbfs = if params.vad_gate_threshold_dbfs.is_finite() {
        params.vad_gate_threshold_dbfs.clamp(-70.0, -20.0)
    } else {
        -50.0
    };
    params.limiter_ceiling_dbfs = if params.limiter_ceiling_dbfs.is_finite() {
        params.limiter_ceiling_dbfs.clamp(-6.0, -0.1)
    } else {
        -0.5
    };
    params
}

/// Zero-allocation 2nd-order Butterworth High-Pass Filter @ 48 kHz (`US-002`, `DR-005`, `DR-007`).
/// Uses `DirectForm1<f32>` so online cutoff retuning (`60..120 Hz`) introduces minimal artifacts.
pub struct HighPassFilter {
    biquad: DirectForm1<f32>,
    cutoff_hz: f32,
}

impl HighPassFilter {
    /// Creates a 48 kHz 2nd-order Butterworth High-Pass Filter with `cutoff_hz` clamped to `[60.0, 120.0]`.
    pub fn new_48k(cutoff_hz: f32) -> Self {
        let clamped_cutoff = if cutoff_hz.is_finite() {
            cutoff_hz.clamp(60.0, 120.0)
        } else {
            80.0
        };
        let coeffs = Self::make_coeffs(clamped_cutoff);
        Self {
            biquad: DirectForm1::<f32>::new(coeffs),
            cutoff_hz: clamped_cutoff,
        }
    }

    /// Updates cutoff frequency online without heap allocations if changed by `> 0.1 Hz`.
    #[inline]
    pub fn set_cutoff_hz(&mut self, cutoff_hz: f32) {
        let clamped = if cutoff_hz.is_finite() {
            cutoff_hz.clamp(60.0, 120.0)
        } else {
            80.0
        };
        if (clamped - self.cutoff_hz).abs() > 0.1 {
            self.cutoff_hz = clamped;
            self.biquad.update_coefficients(Self::make_coeffs(clamped));
        }
    }

    /// Resets IIR delay elements to `0.0` without allocating.
    pub fn reset(&mut self) {
        self.biquad.reset_state();
    }

    /// Filters a fixed 480-sample 48 kHz frame in-place (`DR-005`, `DR-007`).
    #[inline]
    pub fn process_in_place(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) {
        self.process_slice(frame);
    }

    /// Filters an arbitrary slice of 48 kHz mono PCM samples in-place.
    pub fn process_slice(&mut self, samples: &mut [f32]) {
        let mut all_tiny = true;
        for s in samples.iter_mut() {
            let clean_in = sanitize_sample(*s);
            if clean_in.abs() >= 1.0e-20 {
                all_tiny = false;
            }
            let y = self.biquad.run(clean_in);
            *s = sanitize_sample(y);
        }
        // Prevent internal IIR feedback state from lingering in subnormal range on prolonged silence.
        if all_tiny && samples.iter().all(|x| x.abs() == 0.0) {
            self.biquad.reset_state();
        }
    }

    fn make_coeffs(cutoff_hz: f32) -> Coefficients<f32> {
        let fs = (INTERNAL_DSP_SAMPLE_RATE_HZ as f32).hz();
        let f0 = cutoff_hz.hz();
        Coefficients::<f32>::from_params(Type::HighPass, fs, f0, Q_BUTTERWORTH_F32).unwrap_or_else(
            |_| {
                Coefficients::<f32>::from_params(
                    Type::HighPass,
                    48_000.0_f32.hz(),
                    80.0_f32.hz(),
                    Q_BUTTERWORTH_F32,
                )
                .expect("valid static 80 Hz @ 48 kHz Butterworth HPF parameters")
            },
        )
    }
}

/// Post-neural VAD Noise Gate (`US-002`, `DR-005`, `DR-007`):
/// - Threshold: `[-70.0, -20.0] dBFS` (default `-50.0 dBFS`)
/// - Hold window: `150 ms` (`7,200` samples @ 48 kHz)
/// - Exponential release: `80 ms` (`3,840` samples) down to `-24.0 dB` floor (`>= 20 dB` attenuation)
/// - Exponential attack: `3.5 ms` (`<= 5 ms` requirement) back to `0.0 dB` (`1.0` linear)
pub struct VadNoiseGate {
    threshold_dbfs: f32,
    hold_samples_total: usize,
    hold_samples_remaining: usize,
    current_gain: f32,
    floor_gain: f32,
    attack_mul: f32,
    release_mul: f32,
}

impl VadNoiseGate {
    const HOLD_SAMPLES_48K: usize = 7_200; // 150 ms @ 48 kHz
    const RELEASE_SAMPLES_48K: f32 = 3_840.0; // 80 ms @ 48 kHz
    const ATTACK_SAMPLES_48K: f32 = 168.0; // 3.5 ms @ 48 kHz (<= 5 ms AC)
    const FLOOR_ATTEN_DB: f32 = -24.0; // 24 dB floor attenuation (>= 20 dB AC)

    /// Creates a new 48 kHz `VadNoiseGate` with `threshold_dbfs` clamped to `[-70.0, -20.0]`.
    pub fn new_48k(threshold_dbfs: f32) -> Self {
        let floor_gain = dbfs_to_linear(Self::FLOOR_ATTEN_DB);
        // Exact per-sample dB-linear multipliers: floor_gain^(1 / release_samples) and (1/floor_gain)^(1 / attack_samples).
        let release_mul = floor_gain.powf(1.0 / Self::RELEASE_SAMPLES_48K);
        let attack_mul = (1.0 / floor_gain).powf(1.0 / Self::ATTACK_SAMPLES_48K);

        let mut gate = Self {
            threshold_dbfs: -50.0,
            hold_samples_total: Self::HOLD_SAMPLES_48K,
            hold_samples_remaining: 0,
            current_gain: 1.0,
            floor_gain,
            attack_mul,
            release_mul,
        };
        gate.set_threshold_dbfs(threshold_dbfs);
        gate
    }

    /// Updates threshold in `[-70.0, -20.0] dBFS` (`DR-007`).
    #[inline]
    pub fn set_threshold_dbfs(&mut self, threshold_dbfs: f32) {
        self.threshold_dbfs = if threshold_dbfs.is_finite() {
            threshold_dbfs.clamp(-70.0, -20.0)
        } else {
            -50.0
        };
    }

    /// Resets gate envelope to unity gain.
    pub fn reset(&mut self) {
        self.hold_samples_remaining = 0;
        self.current_gain = 1.0;
    }

    /// Applies VAD Noise Gate envelope to a fixed 480-sample 48 kHz frame in-place.
    #[inline]
    pub fn process_in_place(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) {
        self.process_slice(frame);
    }

    /// Applies VAD Noise Gate envelope to a mono 48 kHz slice in-place with zero allocations.
    pub fn process_slice(&mut self, samples: &mut [f32]) {
        if samples.is_empty() {
            return;
        }
        let level_db = rms_dbfs(samples);
        let above_threshold = level_db >= self.threshold_dbfs;

        if above_threshold {
            self.hold_samples_remaining = self.hold_samples_total;
        }

        for s in samples.iter_mut() {
            let clean = sanitize_sample(*s);
            if above_threshold {
                self.current_gain = (self.current_gain * self.attack_mul).min(1.0);
            } else if self.hold_samples_remaining > 0 {
                self.hold_samples_remaining -= 1;
            } else {
                self.current_gain = (self.current_gain * self.release_mul).max(self.floor_gain);
            }
            *s = sanitize_sample(clean * self.current_gain);
        }
    }
}

/// Zero-lookahead Soft Limiter guaranteeing finite samples within `ceiling_dbfs` (`[-6.0, -0.1] dBFS`, `DR-007`).
#[derive(Debug, Clone, Copy)]
pub struct SoftLimiter {
    ceiling_dbfs: f32,
    ceiling_lin: f32,
}

impl SoftLimiter {
    /// Creates a `SoftLimiter` with `ceiling_dbfs` clamped to `[-6.0, -0.1] dBFS`.
    pub fn new(ceiling_dbfs: f32) -> Self {
        let mut limiter = Self {
            ceiling_dbfs: -999.0,
            ceiling_lin: dbfs_to_linear(-0.5),
        };
        limiter.set_ceiling_dbfs(ceiling_dbfs);
        limiter
    }

    /// Updates ceiling in `[-6.0, -0.1] dBFS` (`DR-007`), caching linear threshold when unchanged.
    #[inline]
    pub fn set_ceiling_dbfs(&mut self, ceiling_dbfs: f32) {
        let clamped_db = if ceiling_dbfs.is_finite() {
            ceiling_dbfs.clamp(-6.0, -0.1)
        } else {
            -0.5
        };
        if (clamped_db - self.ceiling_dbfs).abs() > 0.005 {
            self.ceiling_dbfs = clamped_db;
            self.ceiling_lin = dbfs_to_linear(clamped_db).min(HARD_PEAK_CEILING_LINEAR);
        }
    }

    /// Applies soft-knee saturation and hard `-0.1 dBFS` safety bound to a 480-sample frame.
    #[inline]
    pub fn process_in_place(&self, frame: &mut [f32; FRAME_SAMPLES_48K]) {
        self.process_slice(frame);
    }

    /// Applies soft-knee saturation to an arbitrary sample slice in-place.
    pub fn process_slice(&self, samples: &mut [f32]) {
        let ceiling = self.ceiling_lin;
        let knee = 0.80 * ceiling;
        let headroom = (ceiling - knee).max(1.0e-6);

        for s in samples.iter_mut() {
            let x = sanitize_sample(*s);
            let abs_x = x.abs();
            let limited_abs = if abs_x <= knee {
                abs_x
            } else {
                // Smooth C1-continuous hyperbolic tangent saturation approaching `ceiling` asymptotically.
                knee + headroom * ((abs_x - knee) / headroom).tanh()
            };
            let bounded = limited_abs.min(ceiling).min(HARD_PEAK_CEILING_LINEAR);
            *s = sanitize_sample(bounded.copysign(x));
        }
    }
}
