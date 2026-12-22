use core::f64::consts::PI;
use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use crate::denoiser::{DenoiserStage, EcoDenoiserStage};
use crate::filters::sanitize_sample;
use crate::{FRAME_SAMPLES_48K, INTERNAL_DSP_SAMPLE_RATE_HZ};

const FFT_SIZE: usize = 960; // 20.0 ms Vorbis STFT window @ 48 kHz
const HOP_SIZE: usize = FRAME_SAMPLES_48K; // 10.0 ms hop (480 samples)
const FREQ_BINS: usize = FFT_SIZE / 2 + 1; // 481 complex bins (50 Hz spacing)
const NB_ERB: usize = 32; // 32 perceptual ERB bands (0..24 kHz)
const NB_DF_BINS: usize = 96; // Lowest 96 bins (0..4.8 kHz speech harmonics)
const DF_ORDER: usize = 5; // 5-tap complex temporal deep filter
const INV_FFT_SIZE: f32 = 1.0 / (FFT_SIZE as f32);

/// Computes the 32-band ERB frequency bin widths summing to `FREQ_BINS` (`481`).
fn compute_erb_band_widths() -> [usize; NB_ERB] {
    let freq2erb = |f: f32| 9.265_f32 * (f / (24.7 * 9.265)).ln_1p();
    let erb2freq = |e: f32| 24.7_f32 * 9.265 * ((e / 9.265).exp() - 1.0);

    let sr = INTERNAL_DSP_SAMPLE_RATE_HZ as f32;
    let nyquist = sr * 0.5;
    let freq_width = sr / (FFT_SIZE as f32);
    let erb_low = freq2erb(0.0);
    let erb_high = freq2erb(nyquist);
    let step = (erb_high - erb_low) / (NB_ERB as f32);
    let min_nb_freqs: i32 = 2;

    let mut widths = [0_usize; NB_ERB];
    let mut prev_bin: i32 = 0;
    let mut freq_over: i32 = 0;

    for (idx, slot) in widths.iter_mut().enumerate() {
        let f = erb2freq(erb_low + ((idx + 1) as f32) * step);
        let bin = (f / freq_width).round() as i32;
        let mut nb = bin - prev_bin - freq_over;
        if nb < min_nb_freqs {
            freq_over = min_nb_freqs - nb;
            nb = min_nb_freqs;
        } else {
            freq_over = 0;
        }
        *slot = nb as usize;
        prev_bin = bin;
    }

    widths[NB_ERB - 1] += 1;
    let total: usize = widths.iter().sum();
    if total > FREQ_BINS {
        widths[NB_ERB - 1] -= total - FREQ_BINS;
    } else if total < FREQ_BINS {
        widths[NB_ERB - 1] += FREQ_BINS - total;
    }
    widths
}

/// `Max` Zero-Allocation Pure-Rust Hybrid Neural + STFT Deep-Filter Stage (`ADR-008`).
///
/// Combines:
/// 1. Pre-allocated pure-Rust neural GRU voice/Bark core (`EcoDenoiserStage` / `nnnoiseless::RnnModel`).
/// 2. `960`-sample (`20 ms`) Vorbis-windowed `realfft` STFT (`480`-sample `10 ms` hop + `10 ms` lookahead).
/// 3. `32`-band ERB perceptual noise-floor tracker & MMSE-LSA gain suppression.
/// 4. `10 ms`-lookahead spectral-flux transient suppressor targeting mechanical keyboard clicks & clatter.
/// 5. `96`-bin (`0..4.8 kHz`) `5`-tap complex temporal harmonic deep filter & perceptual post-filter.
///
/// Total algorithmic delay: `960` samples (`20.0 ms` @ 48 kHz), 0 heap allocations per frame (`DR-005`).
pub struct MaxDenoiserStage {
    neural_core: EcoDenoiserStage,
    fft_forward: Arc<dyn RealToComplex<f32>>,
    fft_inverse: Arc<dyn ComplexToReal<f32>>,
    fwd_scratch: Vec<Complex32>,
    inv_scratch: Vec<Complex32>,
    vorbis_window: [f32; FFT_SIZE],
    erb_widths: [usize; NB_ERB],
    analysis_mem: [f32; HOP_SIZE],
    synthesis_mem: [f32; HOP_SIZE],
    fft_time_buf: [f32; FFT_SIZE],
    spec_bins: [Complex32; FREQ_BINS],
    spec_work: [Complex32; FREQ_BINS],
    erb_energy: [f32; NB_ERB],
    prev_erb_energy: [f32; NB_ERB],
    noise_floor_erb: [f32; NB_ERB],
    prev_erb_gain: [f32; NB_ERB],
    df_history: [[Complex32; NB_DF_BINS]; DF_ORDER],
    df_hist_cursor: usize,
    noise_bootstrapped_frames: u32,
}

impl MaxDenoiserStage {
    /// Allocates and pre-warms all neural, FFT, ERB, and 5-tap complex deep-filter buffers upfront.
    pub fn new() -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let fft_forward = planner.plan_fft_forward(FFT_SIZE);
        let fft_inverse = planner.plan_fft_inverse(FFT_SIZE);
        let fwd_scratch = fft_forward.make_scratch_vec();
        let inv_scratch = fft_inverse.make_scratch_vec();

        let mut vorbis_window = [0.0_f32; FFT_SIZE];
        let half = HOP_SIZE as f64;
        for (i, w) in vorbis_window.iter_mut().enumerate() {
            let s = (0.5 * PI * ((i as f64) + 0.5) / half).sin();
            *w = (0.5 * pi_sin_sq(s)) as f32;
        }

        let mut stage = Self {
            neural_core: EcoDenoiserStage::new(),
            fft_forward,
            fft_inverse,
            fwd_scratch,
            inv_scratch,
            vorbis_window,
            erb_widths: compute_erb_band_widths(),
            analysis_mem: [0.0; HOP_SIZE],
            synthesis_mem: [0.0; HOP_SIZE],
            fft_time_buf: [0.0; FFT_SIZE],
            spec_bins: [Complex32::new(0.0, 0.0); FREQ_BINS],
            spec_work: [Complex32::new(0.0, 0.0); FREQ_BINS],
            erb_energy: [0.0; NB_ERB],
            prev_erb_energy: [1.0e-4; NB_ERB],
            noise_floor_erb: [1.0e-3; NB_ERB],
            prev_erb_gain: [1.0; NB_ERB],
            df_history: [[Complex32::new(0.0, 0.0); NB_DF_BINS]; DF_ORDER],
            df_hist_cursor: 0,
            noise_bootstrapped_frames: 0,
        };
        stage.warm_up_current_thread();
        stage
    }

    /// Pre-warms thread-local buffers on the worker thread and resets state (`DR-005`).
    pub fn warm_up_current_thread(&mut self) {
        self.neural_core.warm_up_current_thread();
        let mut probe = [0.01_f32; FRAME_SAMPLES_48K];
        for (i, s) in probe.iter_mut().enumerate() {
            if i % 2 == 1 {
                *s = -0.01;
            }
        }
        let _ = self.process_frame_48k(&mut probe);
        self.reset();
    }

    fn apply_stft_deep_filter(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K], vad_prob: f32) {
        // 1. Vorbis-windowed 960-sample analysis ([prev_480, curr_480]) -> 10 ms lookahead over synthesis!
        for i in 0..HOP_SIZE {
            self.fft_time_buf[i] = self.analysis_mem[i] * self.vorbis_window[i];
            self.fft_time_buf[HOP_SIZE + i] = frame[i] * self.vorbis_window[HOP_SIZE + i];
        }
        self.analysis_mem.copy_from_slice(frame);

        if self
            .fft_forward
            .process_with_scratch(
                &mut self.fft_time_buf,
                &mut self.spec_bins,
                &mut self.fwd_scratch,
            )
            .is_err()
        {
            return;
        }

        // 2. Compute 32-band ERB power and high-frequency transient spectral flux.
        let mut bin_cursor = 0_usize;
        let mut low_voice_energy = 1.0e-9_f32;
        let mut high_transient_flux = 0.0_f32;
        let mut high_total_energy = 1.0e-9_f32;

        for (band, &width) in self.erb_widths.iter().enumerate() {
            let mut sum_pwr = 0.0_f32;
            for &c in &self.spec_bins[bin_cursor..(bin_cursor + width)] {
                sum_pwr += c.re * c.re + c.im * c.im;
            }
            let mean_pwr = (sum_pwr / (width as f32)).max(1.0e-12);
            self.erb_energy[band] = mean_pwr;

            if (2..=12).contains(&band) {
                low_voice_energy += mean_pwr;
            } else if band >= 15 {
                high_total_energy += mean_pwr;
                let flux = (mean_pwr - 1.8 * self.prev_erb_energy[band]).max(0.0);
                high_transient_flux += flux;
            }
            bin_cursor += width;
        }

        // Detect impulsive non-harmonic transient bursts (mechanical keyboard clicks / clatter):
        // High positive spectral flux above 1.5 kHz lacking strong voiced low-band harmonics.
        let flux_ratio = high_transient_flux / high_total_energy;
        let hf_dominance = high_total_energy / (low_voice_energy + high_total_energy);
        let transient_penalty = if vad_prob < 0.65 && flux_ratio > 0.35 && hf_dominance > 0.30 {
            // Suppress impulsive transient attack while keeping floor smooth.
            (1.0 - 0.85 * flux_ratio.clamp(0.0, 1.0) * (1.0 - vad_prob)).clamp(0.05, 1.0)
        } else {
            1.0
        };

        // 3. Update per-ERB noise floor (at realfft unnormalized Parseval scale) & compute MMSE-LSA + post-filter gains.
        let is_bootstrapping = self.noise_bootstrapped_frames < 8 && vad_prob < 0.45;
        if is_bootstrapping && high_total_energy > 1.0e-8 {
            self.noise_bootstrapped_frames += 1;
        }
        let non_speech_weight = (1.0 - vad_prob).clamp(0.0, 1.0);
        let mut erb_gains = [1.0_f32; NB_ERB];
        for band in 0..NB_ERB {
            let pwr = self.erb_energy[band];
            let floor = self.noise_floor_erb[band];
            let updated_floor = if is_bootstrapping {
                if self.noise_bootstrapped_frames <= 1 {
                    pwr
                } else {
                    0.50 * floor + 0.50 * pwr
                }
            } else if pwr < floor {
                0.70 * floor + 0.30 * pwr
            } else if vad_prob < 0.40 && transient_penalty > 0.75 {
                let adapt = 0.12 * non_speech_weight;
                (1.0 - adapt) * floor + adapt * pwr
            } else {
                floor
            };
            self.noise_floor_erb[band] = updated_floor.clamp(1.0e-11, 1.0e6);

            // Per-band sudden broadband spike suppression (catches residual keyboard click bursts)
            let band_spike =
                if vad_prob < 0.55 && pwr > 3.2 * self.prev_erb_energy[band] && band >= 8 {
                    0.08
                } else {
                    1.0
                };
            self.prev_erb_energy[band] = pwr;

            // Over-subtracted decision-directed a-priori SNR estimate (`over_sub = 1.85`)
            let over_sub = if vad_prob > 0.60 { 1.15 } else { 1.85 };
            let post_snr = (pwr / (over_sub * self.noise_floor_erb[band]) - 1.0).max(0.0);
            let prev_g = self.prev_erb_gain[band];
            let prior_snr = 0.85 * (prev_g * prev_g * post_snr) + 0.15 * post_snr;
            let wiener_g = prior_snr / (1.0 + prior_snr);

            // DeepFilterNet perceptual post-filter (`beta = 0.03`) sharpens inter-formant noise valleys.
            let pf_beta = 0.03_f32;
            let pf_g = if wiener_g < 0.98 {
                let sin_term = (0.5 * core::f32::consts::PI * wiener_g).sin();
                wiener_g
                    * ((1.0 + pf_beta) / (1.0 + pf_beta / (sin_term * sin_term + 1.0e-6))).sqrt()
            } else {
                wiener_g
            };

            let band_transient = if band >= 10 {
                transient_penalty * band_spike
            } else {
                (1.0 - 0.5 * (1.0 - transient_penalty)) * band_spike
            };

            let min_floor = if vad_prob > 0.70 { 0.22 } else { 0.04 };
            let target_g = (pf_g * band_transient).clamp(min_floor, 1.0);
            let smoothed_g = if target_g >= prev_g {
                0.75 * target_g + 0.25 * prev_g
            } else {
                0.55 * target_g + 0.45 * prev_g
            };
            self.prev_erb_gain[band] = smoothed_g;
            erb_gains[band] = smoothed_g;
        }

        // 4. Apply 32-band ERB mask across all 481 bins into `spec_work`.
        bin_cursor = 0;
        for (band, &g) in erb_gains.iter().enumerate() {
            let width = self.erb_widths[band];
            for (dst, &src) in self.spec_work[bin_cursor..(bin_cursor + width)]
                .iter_mut()
                .zip(&self.spec_bins[bin_cursor..(bin_cursor + width)])
            {
                *dst = src * g;
            }
            bin_cursor += width;
        }

        // 5. 5-tap (`DF_ORDER = 5`) Complex Deep Filtering across lowest 96 bins (0..4.8 kHz):
        // Store current ERB-masked low-band complex spectrum into circular history and apply
        // multi-frame coherent complex tap weighting (reinforces coherent voiced harmonics, cancels random phase noise).
        let cur_slot = self.df_hist_cursor;
        self.df_history[cur_slot].copy_from_slice(&self.spec_work[..NB_DF_BINS]);

        // Causal FIR tap weights centered on newest frame (`cur_slot`):
        // Stronger temporal smoothing during low-VAD noise segments, crisp 0.86 direct weight on speech attacks.
        let tap_weights: [f32; DF_ORDER] = if vad_prob > 0.55 {
            [0.86, 0.08, 0.03, 0.02, 0.01]
        } else {
            [0.62, 0.18, 0.10, 0.06, 0.04]
        };

        for bin in 1..NB_DF_BINS {
            let mut acc = Complex32::new(0.0, 0.0);
            for (tap_offset, &w_tap) in tap_weights.iter().enumerate() {
                let hist_idx = (cur_slot + DF_ORDER - tap_offset) % DF_ORDER;
                acc += self.df_history[hist_idx][bin] * w_tap;
            }
            self.spec_work[bin] = acc;
        }
        self.df_hist_cursor = (cur_slot + 1) % DF_ORDER;

        // Enforce real-only DC and Nyquist bins required by `realfft::ComplexToReal`.
        self.spec_work[0].im = 0.0;
        self.spec_work[FREQ_BINS - 1].im = 0.0;

        // 6. Inverse FFT + Vorbis synthesis window + overlap-add reconstruction.
        if self
            .fft_inverse
            .process_with_scratch(
                &mut self.spec_work,
                &mut self.fft_time_buf,
                &mut self.inv_scratch,
            )
            .is_err()
        {
            return;
        }

        for i in 0..HOP_SIZE {
            let w0 = self.vorbis_window[i];
            let w1 = self.vorbis_window[HOP_SIZE + i];
            let y0 = self.fft_time_buf[i] * INV_FFT_SIZE * w0;
            let y1 = self.fft_time_buf[HOP_SIZE + i] * INV_FFT_SIZE * w1;
            frame[i] = sanitize_sample(y0 + self.synthesis_mem[i]);
            self.synthesis_mem[i] = sanitize_sample(y1);
        }
    }
}

impl Default for MaxDenoiserStage {
    fn default() -> Self {
        Self::new()
    }
}

impl DenoiserStage for MaxDenoiserStage {
    fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> f32 {
        let vad_prob = self.neural_core.process_frame_48k(frame);
        self.apply_stft_deep_filter(frame, vad_prob);
        vad_prob
    }

    #[inline]
    fn latency_samples(&self) -> usize {
        // 480 samples (Stage 1 neural core) + 480 samples (Stage 2 960-pt Vorbis STFT) = 960 samples (20.0 ms).
        self.neural_core.latency_samples() + HOP_SIZE
    }

    fn reset(&mut self) {
        self.neural_core.reset();
        self.analysis_mem.fill(0.0);
        self.synthesis_mem.fill(0.0);
        self.fft_time_buf.fill(0.0);
        self.spec_bins.fill(Complex32::new(0.0, 0.0));
        self.spec_work.fill(Complex32::new(0.0, 0.0));
        self.erb_energy.fill(0.0);
        self.prev_erb_energy.fill(1.0e-7);
        self.noise_floor_erb.fill(1.0e-6);
        self.prev_erb_gain.fill(1.0);
        for slot in &mut self.df_history {
            slot.fill(Complex32::new(0.0, 0.0));
        }
        self.df_hist_cursor = 0;
        self.noise_bootstrapped_frames = 0;
    }
}

#[inline]
fn pi_sin_sq(s: f64) -> f64 {
    2.0 * (0.5 * PI * s * s).sin()
}
