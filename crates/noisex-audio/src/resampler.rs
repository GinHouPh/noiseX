#![forbid(unsafe_code)]

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Adjustable, Async, FixedAsync, PolynomialDegree, Resampler};

use crate::backend::AudioBackendError;

/// Maximum relative resampling excursion (`±0.5%` = `±5000 ppm`, `< 9` cents pitch shift, `CR-004`).
pub const MAX_DRIFT_RATIO_OFFSET: f64 = 0.005;

/// Sub-chunk size in input frames (`32` frames < `0.7 ms` quantization ripple, keeping ring fill within `±0.4 ms`).
const RESAMPLER_SUBCHUNK_FRAMES: usize = 32;

/// Proportional-Integral (PI) clock-drift ratio controller (`CR-004`).
#[derive(Debug, Clone)]
pub struct PiDriftController {
    target_frames: f64,
    kp: f64,
    ki: f64,
    integral_error: f64,
    smoothed_error: f64,
    last_adj: f64,
}

impl PiDriftController {
    /// Creates a new PI drift controller targeting `target_ring_frames` (`240` frames = `5.0 ms` @ 48 kHz).
    pub fn new(target_ring_frames: usize) -> Self {
        Self {
            target_frames: target_ring_frames as f64,
            // Softened gains (`TASK-031`): WASAPI fill sawtooths ±480 frames per
            // callback period, so strong proportional action turned fill wander
            // into ±3000 ppm drift swings on real devices. Gentle P + heavy
            // smoothing lets the integral term hold steady-state accuracy
            // (still converges +-150 ppm in simulated soaks, `drift_stability`).
            kp: 1.2e-5,
            ki: 1.5e-6,
            integral_error: 0.0,
            smoothed_error: 0.0,
            last_adj: 0.0,
        }
    }

    /// Updates the PI controller from `effective_fill_frames` and returns relative resampling ratio `1.0 - adj` (`CR-004`).
    #[inline]
    pub fn update_relative_ratio(&mut self, effective_fill_frames: f64) -> f64 {
        let raw_err = effective_fill_frames - self.target_frames;
        // Low-pass filter instantaneous sub-chunk jitter before proportional action
        // (`TASK-031`: alpha 0.35 -> 0.15 so the 480-frame WASAPI sawtooth is
        // attenuated before it can move the estimate, while keeping enough
        // proportional action to dither the resampler ratio quantization).
        self.smoothed_error = 0.15 * raw_err + 0.85 * self.smoothed_error;

        let max_integral = MAX_DRIFT_RATIO_OFFSET / self.ki;
        self.integral_error =
            (self.integral_error + self.smoothed_error).clamp(-max_integral, max_integral);

        let adj = (self.kp * self.smoothed_error + self.ki * self.integral_error)
            .clamp(-MAX_DRIFT_RATIO_OFFSET, MAX_DRIFT_RATIO_OFFSET);
        self.last_adj = adj;
        1.0 - adj
    }

    /// Returns the current clock-drift compensation offset in parts-per-million (`ppm`).
    #[inline]
    pub fn drift_ppm(&self) -> f32 {
        (self.last_adj * 1_000_000.0) as f32
    }

    /// Resets integral and smoothed error accumulators after a stream restart (`CR-004`).
    pub fn reset(&mut self) {
        self.integral_error = 0.0;
        self.smoothed_error = 0.0;
        self.last_adj = 0.0;
    }
}

/// Real-time zero-allocation sample-rate converter & clock-drift compensator (`rubato 5.1.1`, `ADR-004`, `CR-004`).
pub struct AdaptiveResampler {
    resampler: Async<f32>,
    channels: usize,
    base_ratio: f64,
    drift_pi: PiDriftController,
    staging_buf: Vec<f32>,
    staging_frames: usize,
}

impl AdaptiveResampler {
    /// Allocates and pre-warms an `AdaptiveResampler` converting `input_sr_hz` → `output_sr_hz`
    /// across `channels` (`1..=8`), steering toward `target_ring_frames` (`240` frames = `5.0 ms`).
    pub fn new(
        input_sr_hz: u32,
        output_sr_hz: u32,
        channels: usize,
        max_expected_call_frames: usize,
        target_ring_frames: usize,
    ) -> Result<Self, AudioBackendError> {
        if input_sr_hz == 0 || output_sr_hz == 0 || channels == 0 {
            return Err(AudioBackendError::EndpointOpenFailed(
                "resampler sample rates and channels must be non-zero".to_string(),
            ));
        }

        let base_ratio = (output_sr_hz as f64) / (input_sr_hz as f64);
        // Allow +-2% relative excursion capacity (CR-004 clamps runtime adjustments to +-0.5%).
        let resampler = Async::<f32>::new_poly(
            base_ratio,
            1.02,
            PolynomialDegree::Cubic,
            RESAMPLER_SUBCHUNK_FRAMES,
            channels,
            FixedAsync::Input,
        )
        .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

        let staging_cap_frames =
            (max_expected_call_frames.max(4096) + RESAMPLER_SUBCHUNK_FRAMES * 4) * channels;

        Ok(Self {
            resampler,
            channels,
            base_ratio,
            drift_pi: PiDriftController::new(target_ring_frames),
            staging_buf: vec![0.0_f32; staging_cap_frames],
            staging_frames: 0,
        })
    }

    /// Updates resampling ratio using `current_ring_frames` (accounting for staged sub-chunk remainder)
    /// and returns current `drift_ppm` (`CR-004`, zero heap allocations).
    pub fn update_from_ring_fill(&mut self, current_ring_frames: usize) -> f32 {
        let effective_fill =
            (current_ring_frames as f64) + (self.staging_frames as f64) * self.base_ratio;
        let rel_ratio = self.drift_pi.update_relative_ratio(effective_fill);
        let _ = self.resampler.set_resample_ratio_relative(rel_ratio, true);
        self.drift_pi.drift_ppm()
    }

    /// Explicitly sets relative ratio in `[0.995, 1.005]` without PI feedback (e.g. fixed offline ratio).
    pub fn set_relative_ratio(&mut self, rel_ratio: f64) {
        let clamped = rel_ratio.clamp(1.0 - MAX_DRIFT_RATIO_OFFSET, 1.0 + MAX_DRIFT_RATIO_OFFSET);
        let _ = self.resampler.set_resample_ratio_relative(clamped, true);
    }

    /// Returns current PI drift estimate in parts-per-million (`ppm`).
    #[inline]
    pub fn drift_ppm(&self) -> f32 {
        self.drift_pi.drift_ppm()
    }

    /// Resets resampler history, staged sub-chunk remainder, and PI controller (`DR-005`).
    pub fn reset(&mut self) {
        self.resampler.reset();
        self.drift_pi.reset();
        self.staging_frames = 0;
    }

    /// Resamples interleaved `input` samples into caller-provided `out_buf` with **zero heap allocations** (`DR-005`),
    /// returning the number of interleaved `f32` samples written to `out_buf`.
    pub fn process_interleaved(&mut self, input: &[f32], out_buf: &mut [f32]) -> usize {
        let ch = self.channels;
        let in_frames = input.len() / ch;
        let max_staging_frames = self.staging_buf.len() / ch;
        let copy_frames = in_frames.min(max_staging_frames.saturating_sub(self.staging_frames));

        if copy_frames > 0 {
            let start = self.staging_frames * ch;
            let count = copy_frames * ch;
            self.staging_buf[start..(start + count)].copy_from_slice(&input[..count]);
            self.staging_frames += copy_frames;
        }

        let mut consumed_frames = 0_usize;
        let mut written_frames = 0_usize;
        let max_out_frames = out_buf.len() / ch;

        while self.staging_frames - consumed_frames >= self.resampler.input_frames_next() {
            let need_in = self.resampler.input_frames_next();
            let need_out = self.resampler.output_frames_next();
            if written_frames + need_out > max_out_frames {
                break;
            }

            let in_slice =
                &self.staging_buf[(consumed_frames * ch)..((consumed_frames + need_in) * ch)];
            let out_slice = &mut out_buf[(written_frames * ch)..((written_frames + need_out) * ch)];

            let Ok(in_adapter) = InterleavedSlice::new(in_slice, ch, need_in) else {
                break;
            };
            let Ok(mut out_adapter) = InterleavedSlice::new_mut(out_slice, ch, need_out) else {
                break;
            };

            match self
                .resampler
                .process_into_buffer(&in_adapter, &mut out_adapter, None)
            {
                Ok((used_in, prod_out)) => {
                    consumed_frames += used_in;
                    written_frames += prod_out;
                }
                Err(_) => break,
            }
        }

        // Shift remaining `< 32` staged frames down to index 0 in-place without allocating.
        let remaining_frames = self.staging_frames.saturating_sub(consumed_frames);
        if consumed_frames > 0 && remaining_frames > 0 {
            self.staging_buf
                .copy_within((consumed_frames * ch)..(self.staging_frames * ch), 0);
        }
        self.staging_frames = remaining_frames;

        written_frames * ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TASK-031: WASAPI ring fill sawtooths by a full 480-frame period every
    /// callback period. Feeding that alternating fill (mean == target) must
    /// not drive the drift estimate toward the ±5000 ppm clamps.
    #[test]
    fn test_pi_drift_damps_wasapi_fill_sawtooth() {
        let mut pi = PiDriftController::new(720);
        let mut max_after_warmup = 0.0_f32;
        for step in 0..600 {
            let fill = if step % 2 == 0 { 240.0 } else { 1200.0 };
            pi.update_relative_ratio(fill);
            if step >= 300 {
                max_after_warmup = max_after_warmup.max(pi.drift_ppm().abs());
            }
        }
        assert!(
            max_after_warmup < 1000.0,
            "sawtooth-driven drift must stay well clear of the ±5000 ppm clamps, got {max_after_warmup}"
        );
    }
}
