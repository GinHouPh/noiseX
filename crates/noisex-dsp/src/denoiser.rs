use nnnoiseless::DenoiseState;

use crate::filters::sanitize_sample;
use crate::FRAME_SAMPLES_48K;

/// 16-bit signed PCM scaling factor expected by `nnnoiseless` (`[-32768.0, 32767.0]`).
const RNNOISE_PCM_SCALE: f32 = 32_767.0;
const INV_RNNOISE_PCM_SCALE: f32 = 1.0 / RNNOISE_PCM_SCALE;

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

/// `Eco` pure-Rust RNNoise denoiser stage (`nnnoiseless 0.5.2`, `ADR-003`).
pub struct EcoDenoiserStage {
    state: Box<DenoiseState<'static>>,
    in_scaled: [f32; FRAME_SAMPLES_48K],
    out_scaled: [f32; FRAME_SAMPLES_48K],
    silent_frames_run: u32,
}

impl EcoDenoiserStage {
    /// Allocates and pre-warms an `EcoDenoiserStage` (initializing `nnnoiseless` `OnceCell` and
    /// `easyfft` thread-local scratch buffers so subsequent `process_frame_48k` calls allocate 0 bytes).
    pub fn new() -> Self {
        let mut stage = Self {
            state: DenoiseState::new(),
            in_scaled: [0.0; FRAME_SAMPLES_48K],
            out_scaled: [0.0; FRAME_SAMPLES_48K],
            silent_frames_run: 0,
        };
        stage.warm_up_current_thread();
        stage
    }

    /// Pre-populates `easyfft` thread-local FFT scratch buffers on the calling thread (`DR-005`)
    /// and flushes internal overlap-add buffers back to silence.
    pub fn warm_up_current_thread(&mut self) {
        // Non-silent frame ensures both forward FFT and inverse synthesis paths warm up thread-locals.
        let mut probe = [0.01_f32; FRAME_SAMPLES_48K];
        for (i, s) in probe.iter_mut().enumerate() {
            if i % 2 == 1 {
                *s = -0.01;
            }
        }
        let _ = self.process_frame_48k(&mut probe);
        self.reset();
    }
}

impl Default for EcoDenoiserStage {
    fn default() -> Self {
        Self::new()
    }
}

impl DenoiserStage for EcoDenoiserStage {
    fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> f32 {
        let mut max_abs = 0.0_f32;
        for (i, (dst, &src)) in self.in_scaled.iter_mut().zip(frame.iter()).enumerate() {
            let clean = sanitize_sample(src).clamp(-1.0, 1.0);
            let a = clean.abs();
            if a > max_abs {
                max_abs = a;
            }
            // Alternating +-1e-5 Nyquist bias in 16-bit [-32767, 32767] scale (~ -190 dBFS)
            // keeps squared pitch/LPC autocorrelations (~1e-10) 28 orders of magnitude above
            // x86 subnormals, while staying well below nnnoiseless' `e < 0.04` silence gate.
            let anti_denormal = if i & 1 == 0 { 1.0e-5_f32 } else { -1.0e-5_f32 };
            *dst = clean * RNNOISE_PCM_SCALE + anti_denormal;
        }

        if max_abs < 1.0e-6 {
            self.silent_frames_run = self.silent_frames_run.saturating_add(1);
            if self.silent_frames_run > 5 {
                frame.fill(0.0);
                return 0.0;
            }
        } else {
            self.silent_frames_run = 0;
        }

        let vad_prob = self
            .state
            .process_frame(&mut self.out_scaled[..], &self.in_scaled[..]);

        for (dst, &src) in frame.iter_mut().zip(self.out_scaled.iter()) {
            let unscaled = src * INV_RNNOISE_PCM_SCALE;
            *dst = if !unscaled.is_finite() || unscaled.abs() < 1.0e-8 {
                0.0
            } else {
                unscaled
            };
        }

        if vad_prob.is_finite() {
            vad_prob.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    #[inline]
    fn latency_samples(&self) -> usize {
        // nnnoiseless uses a 960-sample Vorbis window with 480-sample hop (1 frame overlap-add delay).
        FRAME_SAMPLES_48K
    }

    fn reset(&mut self) {
        // Flush 1728-sample pitch/input memory and 480-sample synthesis memory without heap allocation.
        for (i, dst) in self.in_scaled.iter_mut().enumerate() {
            *dst = if i & 1 == 0 { 1.0e-5_f32 } else { -1.0e-5_f32 };
        }
        self.out_scaled.fill(0.0);
        for _ in 0..5 {
            let _ = self
                .state
                .process_frame(&mut self.out_scaled[..], &self.in_scaled[..]);
        }
        self.silent_frames_run = 6;
    }
}
