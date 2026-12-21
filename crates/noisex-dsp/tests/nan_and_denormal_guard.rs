use core::f32::consts::PI;

use noisex_dsp::{
    compute_frame_metrics, downmix_to_mono, peak_dbfs, rms_dbfs, sanitize_dsp_params,
    DenoiserStage, DspParamsSnapshot, EcoDenoiserStage, HighPassFilter, SoftLimiter, VadNoiseGate,
    FRAME_SAMPLES_48K, INTERNAL_DSP_SAMPLE_RATE_HZ,
};

fn generate_sine_wave(freq_hz: f32, amplitude: f32, num_samples: usize) -> Vec<f32> {
    (0..num_samples)
        .map(|n| {
            amplitude
                * (2.0 * PI * freq_hz * (n as f32) / (INTERNAL_DSP_SAMPLE_RATE_HZ as f32)).sin()
        })
        .collect()
}

#[test]
fn test_dr007_parameter_clamping_denormal_and_nan_protection() {
    let dirty = DspParamsSnapshot {
        suppression_strength: f32::NAN,
        hpf_cutoff_hz: 5.0,
        vad_gate_threshold_dbfs: 12.0,
        limiter_ceiling_dbfs: 3.0,
        ..DspParamsSnapshot::default()
    };
    let clean = sanitize_dsp_params(dirty);
    assert!((clean.suppression_strength - 0.85).abs() < 1e-6);
    assert!((clean.hpf_cutoff_hz - 60.0).abs() < 1e-6);
    assert!((clean.vad_gate_threshold_dbfs - (-20.0)).abs() < 1e-6);
    assert!((clean.limiter_ceiling_dbfs - (-0.1)).abs() < 1e-6);

    let mut hpf = HighPassFilter::new_48k(80.0);
    let mut gate = VadNoiseGate::new_48k(-50.0);
    let limiter = SoftLimiter::new(-0.5);
    let mut eco = EcoDenoiserStage::new();

    // Feed NaNs, Infinities, extreme spikes, and subnormals (< 1e-30) across 60s (6,000 frames).
    // Classical IIR/gate/limiter run all 6,000 frames in every profile; Eco neural stage runs all
    // 6,000 frames in `--release` and 150 frames in unoptimized debug builds so debug CI stays fast.
    let eco_frames = if cfg!(debug_assertions) { 150 } else { 6_000 };
    for frame_idx in 0..6_000 {
        let mut frame = [0.0_f32; FRAME_SAMPLES_48K];
        if frame_idx == 0 {
            frame[0] = f32::NAN;
            frame[1] = f32::INFINITY;
            frame[2] = f32::NEG_INFINITY;
            frame[3] = 25.0;
            frame[4] = -25.0;
        } else {
            frame.fill(1.0e-35);
        }

        hpf.process_in_place(&mut frame);
        let vad = if frame_idx < eco_frames {
            eco.process_frame_48k(&mut frame)
        } else {
            0.0
        };
        gate.process_in_place(&mut frame);
        limiter.process_in_place(&mut frame);

        assert!(vad.is_finite());
        for &s in &frame {
            assert!(s.is_finite(), "output sample must never be NaN or Inf");
            assert!(
                s.abs() == 0.0 || s.abs() >= 1.0e-30,
                "denormals must be flushed to 0.0"
            );
            assert!(
                s.abs() <= 0.98856,
                "DR-007 peak ceiling <= -0.1 dBFS violated: {s}"
            );
        }
    }
}

#[test]
fn test_us002_hpf_80hz_attenuates_30hz_rumble_and_preserves_speech_band() {
    let mut hpf_low = HighPassFilter::new_48k(80.0);
    let rumble_in = generate_sine_wave(30.0, 0.5, 48_000);
    let mut rumble_out = rumble_in.clone();
    for chunk in rumble_out.chunks_exact_mut(FRAME_SAMPLES_48K) {
        hpf_low.process_slice(chunk);
    }
    // Measure steady-state second half after IIR transient settles.
    let in_db = rms_dbfs(&rumble_in[24_000..]);
    let out_db = rms_dbfs(&rumble_out[24_000..]);
    let atten_30hz = in_db - out_db;
    assert!(
        atten_30hz >= 15.0,
        "Expected >= 15 dB attenuation at 30 Hz, got {atten_30hz:.2} dB"
    );

    for &speech_hz in &[300.0_f32, 1_000.0, 3_400.0] {
        let mut hpf_speech = HighPassFilter::new_48k(80.0);
        let speech_in = generate_sine_wave(speech_hz, 0.5, 24_000);
        let mut speech_out = speech_in.clone();
        for chunk in speech_out.chunks_exact_mut(FRAME_SAMPLES_48K) {
            hpf_speech.process_slice(chunk);
        }
        let ripple_db = (rms_dbfs(&speech_in[12_000..]) - rms_dbfs(&speech_out[12_000..])).abs();
        assert!(
            ripple_db <= 0.5,
            "Speech passband ripple at {speech_hz} Hz exceeded 0.5 dB: {ripple_db:.3} dB"
        );
    }
}

#[test]
fn test_us002_vad_noise_gate_hold_release_and_fast_attack() {
    let mut gate = VadNoiseGate::new_48k(-40.0);

    // 1. Active speech (-12 dBFS) opens gate to unity (0 dB attenuation).
    let speech = generate_sine_wave(440.0, 0.25, FRAME_SAMPLES_48K * 5);
    let mut buf = speech.clone();
    for chunk in buf.chunks_exact_mut(FRAME_SAMPLES_48K) {
        gate.process_slice(chunk);
    }
    let open_diff =
        (rms_dbfs(&speech[FRAME_SAMPLES_48K..]) - rms_dbfs(&buf[FRAME_SAMPLES_48K..])).abs();
    assert!(
        open_diff < 0.2,
        "Gate should be fully open on active speech"
    );

    // 2. Low floor hiss (-55 dBFS, below -40 dBFS threshold):
    // During first 150 ms (15 frames), hold keeps gate open; after 150 ms + 80 ms (23+ frames), >= 20 dB attenuation.
    let hiss_frame = generate_sine_wave(1_200.0, 0.0017, FRAME_SAMPLES_48K);
    let hiss_in_db = rms_dbfs(&hiss_frame);

    let mut held_out = hiss_frame.clone();
    for _ in 0..10 {
        held_out.copy_from_slice(&hiss_frame);
        gate.process_slice(&mut held_out);
    }
    assert!(
        (hiss_in_db - rms_dbfs(&held_out)).abs() < 1.0,
        "Gate must hold open during 150 ms hold window"
    );

    let mut gated_out = hiss_frame.clone();
    for _ in 0..20 {
        gated_out.copy_from_slice(&hiss_frame);
        gate.process_slice(&mut gated_out);
    }
    let floor_atten_db = hiss_in_db - rms_dbfs(&gated_out);
    assert!(
        floor_atten_db >= 20.0,
        "Expected >= 20 dB gate floor attenuation after hold+release, got {floor_atten_db:.2} dB"
    );

    // 3. Speech resumes: attack recovers within <= 5 ms (240 samples).
    let mut resume_frame = generate_sine_wave(440.0, 0.25, FRAME_SAMPLES_48K);
    let ref_tail_db = rms_dbfs(&resume_frame[240..]);
    gate.process_slice(&mut resume_frame);
    let recovered_tail_db = rms_dbfs(&resume_frame[240..]);
    assert!(
        (ref_tail_db - recovered_tail_db).abs() < 0.5,
        "Gate attack must open within <= 5 ms (240 samples)"
    );
}

#[test]
fn test_cr001_and_cr002_downmix_and_silence_floor_formulas() {
    let stereo = [0.8_f32, -0.4, 0.2, 0.6];
    let mut mono = [0.0_f32; 2];
    downmix_to_mono(&stereo, 2, &mut mono);
    assert!((mono[0] - 0.2).abs() < 1e-6);
    assert!((mono[1] - 0.4).abs() < 1e-6);

    // Edge case: 0 channels or empty slice must never divide by zero or return -Inf/NaN.
    let mut zero_ch_out = [1.0_f32; 2];
    downmix_to_mono(&[], 0, &mut zero_ch_out);
    assert_eq!(zero_ch_out, [0.0, 0.0]);
    assert_eq!(rms_dbfs(&[]), -96.0);
    assert_eq!(rms_dbfs(&[0.0; 480]), -96.0);
    assert_eq!(peak_dbfs(&[0.0; 480]), -96.0);

    let loud = [0.5_f32; 480];
    let quiet = [0.05_f32; 480];
    let metrics = compute_frame_metrics(&loud, &quiet, 0.9);
    assert!((metrics.attenuation_db - 20.0).abs() < 0.1);
}

#[test]
fn test_eco_rnnoise_attenuates_broadband_noise_floor() {
    let mut eco = EcoDenoiserStage::new();
    // Deterministic pseudo-random stationary white/pink noise at -22 dBFS across 100 frames (1.0 s).
    let mut lcg: u32 = 0x1234_5678;
    let mut in_energy_db_sum = 0.0_f32;
    let mut out_energy_db_sum = 0.0_f32;
    let mut measured_frames = 0_u32;

    for idx in 0..100 {
        let mut frame = [0.0_f32; FRAME_SAMPLES_48K];
        for s in &mut frame {
            lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let unit = ((lcg >> 9) as f32 / ((1_u32 << 23) as f32)) * 2.0 - 1.0;
            *s = unit * 0.08;
        }
        let before_db = rms_dbfs(&frame);
        let _vad = eco.process_frame_48k(&mut frame);
        let after_db = rms_dbfs(&frame);

        // Allow 20 frames (200 ms) for RNNoise noise-floor estimator warm-up.
        if idx >= 20 {
            in_energy_db_sum += before_db;
            out_energy_db_sum += after_db;
            measured_frames += 1;
        }
    }

    let avg_reduction_db = (in_energy_db_sum - out_energy_db_sum) / (measured_frames as f32);
    assert!(
        avg_reduction_db >= 15.0,
        "Expected Eco RNNoise to attenuate stationary broadband noise significantly, got {avg_reduction_db:.2} dB"
    );
}
