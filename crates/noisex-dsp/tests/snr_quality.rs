use core::f32::consts::PI;
use core::sync::atomic::Ordering;
use std::sync::Arc;

use noisex_dsp::{
    peak_dbfs, rms_dbfs, AtomicDspParams, DenoiserProfile, DspChain, FRAME_SAMPLES_48K,
    INTERNAL_DSP_SAMPLE_RATE_HZ,
};

/// Generates a deterministic 3.0-second (300-frame @ 48 kHz) noisy call fixture combining:
/// - Speech segments (`0.5..1.3s` and `1.8..2.6s`): harmonic voiced vowel speech (`F0 = 145 Hz` + harmonics)
/// - Background noise across the entire 3.0s: stationary fan/hiss + sharp transient keyboard click bursts
///   every 100 ms (`1.8–6.5 kHz` damped impulses).
fn build_noisy_voice_fixture() -> (Vec<f32>, Vec<bool>) {
    let num_frames = 300;
    let total_samples = num_frames * FRAME_SAMPLES_48K;
    let sr = INTERNAL_DSP_SAMPLE_RATE_HZ as f32;

    let mut samples = vec![0.0_f32; total_samples];
    let mut is_speech_frame = vec![false; num_frames];
    let mut lcg: u32 = 0xCAFE_BABE;

    for (frame_idx, speech_flag) in is_speech_frame.iter_mut().enumerate() {
        let t_frame = (frame_idx as f32) * 0.010;
        let speech_active = (0.50..1.30).contains(&t_frame) || (1.80..2.60).contains(&t_frame);
        *speech_flag = speech_active;

        for i in 0..FRAME_SAMPLES_48K {
            let idx = frame_idx * FRAME_SAMPLES_48K + i;
            let t = (idx as f32) / sr;

            // Stationary broadband fan/room noise + desk rumble (~ -23 dBFS)
            lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let white = ((lcg >> 9) as f32 / ((1_u32 << 23) as f32)) * 2.0 - 1.0;
            let mut sample = white * 0.065 + 0.040 * (2.0 * PI * 35.0 * t).sin();

            // Realistic broadband mechanical keyboard switch clatter burst (4 ms damped high-frequency
            // stochastic impact every 250 ms during non-speech typing pauses)
            if !speech_active && (frame_idx % 25 == 10) && i < 192 {
                lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let burst_noise = ((lcg >> 9) as f32 / ((1_u32 << 23) as f32)) * 2.0 - 1.0;
                let env = (-(i as f32) / 36.0).exp();
                sample += 0.22 * env * burst_noise;
            }

            // Harmonic voiced speech signal (~ -11 dBFS)
            if speech_active {
                let f0 = 145.0_f32;
                let mut voice = 0.0_f32;
                for h in 1..=14 {
                    let fh = f0 * (h as f32);
                    // Vowel formant emphasis near 500 Hz and 1500 Hz
                    let weight = 1.0 / (h as f32).powf(0.75);
                    voice += weight * (2.0 * PI * fh * t).sin();
                }
                sample += voice * 0.16;
            }

            samples[idx] = sample.clamp(-0.95, 0.95);
        }
    }

    (samples, is_speech_frame)
}

fn evaluate_profile(profile: DenoiserProfile) -> (f32, f32, f32) {
    let (noisy, is_speech_frame) = build_noisy_voice_fixture();
    let params = Arc::new(AtomicDspParams::default());
    params
        .profile_is_max
        .store(matches!(profile, DenoiserProfile::Max), Ordering::Relaxed);
    params.strength.store(1.0);

    let mut chain = DspChain::new(Arc::clone(&params));
    chain.warm_up_current_thread();

    let mut noise_in_sq = 0.0_f64;
    let mut noise_out_sq = 0.0_f64;
    let mut noise_count = 0_usize;

    let mut speech_out_samples = Vec::new();
    let mut all_out = Vec::with_capacity(noisy.len());

    for (frame_idx, chunk) in noisy.chunks_exact(FRAME_SAMPLES_48K).enumerate() {
        let mut frame = [0.0_f32; FRAME_SAMPLES_48K];
        frame.copy_from_slice(chunk);
        let _metrics = chain.process_frame_48k(&mut frame);

        for &s in &frame {
            assert!(
                s.is_finite(),
                "NFR-003 violated: non-finite sample in {profile:?}"
            );
        }
        all_out.extend_from_slice(&frame);

        // Measure steady non-speech noise floor frames (skipping 250 ms startup & speech release tails)
        let in_pure_noise_window = (25..45).contains(&frame_idx)
            || (155..175).contains(&frame_idx)
            || (282..298).contains(&frame_idx);
        if in_pure_noise_window && !is_speech_frame[frame_idx] {
            for (&x_in, &x_out) in chunk.iter().zip(frame.iter()) {
                noise_in_sq += (x_in as f64) * (x_in as f64);
                noise_out_sq += (x_out as f64) * (x_out as f64);
                noise_count += 1;
            }
        }

        if (60..120).contains(&frame_idx) {
            speech_out_samples.extend_from_slice(&frame);
        }
    }

    let in_rms = ((noise_in_sq / (noise_count as f64)).sqrt()) as f32;
    let out_rms = ((noise_out_sq / (noise_count as f64)).sqrt()).max(1.584_893e-5) as f32;
    let noise_reduction_db = 20.0 * (in_rms / out_rms).log10();
    let speech_rms_db = rms_dbfs(&speech_out_samples);
    let max_peak_db = peak_dbfs(&all_out);

    (noise_reduction_db, speech_rms_db, max_peak_db)
}

#[test]
fn test_nfr003_eco_and_max_achieve_at_least_18db_noise_floor_reduction_without_clipping() {
    let (eco_nr_db, eco_speech_db, eco_peak_db) = evaluate_profile(DenoiserProfile::Eco);
    let (max_nr_db, max_speech_db, max_peak_db) = evaluate_profile(DenoiserProfile::Max);

    assert!(
        eco_nr_db >= 18.0,
        "NFR-003 violated for Eco: expected >= 18.0 dB noise floor attenuation, got {eco_nr_db:.2} dB"
    );
    assert!(
        max_nr_db >= 18.0,
        "NFR-003 violated for Max: expected >= 18.0 dB noise floor attenuation, got {max_nr_db:.2} dB"
    );
    assert!(
        max_nr_db >= eco_nr_db,
        "Expected Max profile ({max_nr_db:.2} dB) to match or exceed Eco ({eco_nr_db:.2} dB) on transient+stationary noise"
    );
    assert!(
        eco_speech_db > -25.0 && max_speech_db > -25.0,
        "Speech signal must remain intact (Eco={eco_speech_db:.2} dBFS, Max={max_speech_db:.2} dBFS)"
    );
    assert!(
        eco_peak_db <= -0.099 && max_peak_db <= -0.099,
        "DR-007 / NFR-003 peak ceiling <= -0.1 dBFS violated (Eco={eco_peak_db:.3}, Max={max_peak_db:.3})"
    );
}
