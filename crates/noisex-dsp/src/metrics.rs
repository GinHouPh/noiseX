use crate::AudioMetrics;

/// Canonical `-96.0 dBFS` silence floor linear amplitude (`10^(-96/20) = 1.5848932e-5`, `CR-002`).
pub const SILENCE_FLOOR_LINEAR: f32 = 1.584_893_2e-5;

/// Canonical `-96.0 dBFS` silence floor in decibels (`CR-002`).
pub const SILENCE_FLOOR_DBFS: f32 = -96.0;

/// Converts a linear amplitude (`>= 0.0`) to `dBFS` floored at `-96.0 dBFS` (`CR-002`).
#[inline]
pub fn linear_to_dbfs(amplitude: f32) -> f32 {
    if !amplitude.is_finite() || amplitude <= SILENCE_FLOOR_LINEAR {
        SILENCE_FLOOR_DBFS
    } else {
        (20.0 * amplitude.log10()).max(SILENCE_FLOOR_DBFS)
    }
}

/// Converts `dBFS` to linear amplitude (`10^(db / 20)`).
#[inline]
pub fn dbfs_to_linear(dbfs: f32) -> f32 {
    if !dbfs.is_finite() {
        1.0
    } else {
        10.0_f32.powf(dbfs / 20.0)
    }
}

/// Linear-average multi-channel interleaved PCM downmix to mono (`CR-001`).
///
/// Formula: `mono[i] = (1.0 / C as f32) * sum_{c=0..C-1}(interleaved[i * C + c])`.
/// If `channels == 0`, fills `out_mono` with `0.0` without dividing.
pub fn downmix_to_mono(interleaved: &[f32], channels: usize, out_mono: &mut [f32]) {
    if channels == 0 {
        out_mono.fill(0.0);
        return;
    }
    let inv_c = 1.0 / (channels as f32);
    for (frame_idx, dst) in out_mono.iter_mut().enumerate() {
        let base = frame_idx * channels;
        if base + channels <= interleaved.len() {
            let mut acc = 0.0_f32;
            for c in 0..channels {
                let s = interleaved[base + c];
                if s.is_finite() {
                    acc += s;
                }
            }
            *dst = acc * inv_c;
        } else {
            *dst = 0.0;
        }
    }
}

/// Computes RMS audio level in `dBFS` with `-96.0 dBFS` silence floor (`CR-002`).
pub fn rms_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return SILENCE_FLOOR_DBFS;
    }
    let mut sum_sq = 0.0_f32;
    for &x in samples {
        if x.is_finite() {
            sum_sq += x * x;
        }
    }
    let rms = (sum_sq / (samples.len() as f32)).sqrt();
    if rms <= SILENCE_FLOOR_LINEAR {
        SILENCE_FLOOR_DBFS
    } else {
        (20.0 * rms.log10()).max(SILENCE_FLOOR_DBFS)
    }
}

/// Computes peak audio level in `dBFS` with `-96.0 dBFS` silence floor (`CR-002`).
pub fn peak_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return SILENCE_FLOOR_DBFS;
    }
    let mut peak = 0.0_f32;
    for &x in samples {
        if x.is_finite() {
            let a = x.abs();
            if a > peak {
                peak = a;
            }
        }
    }
    linear_to_dbfs(peak)
}

/// Computes full `AudioMetrics` comparing pre-DSP `input` against post-DSP `output` (`CR-002`).
pub fn compute_frame_metrics(input: &[f32], output: &[f32], vad_speech_prob: f32) -> AudioMetrics {
    let input_rms_dbfs = rms_dbfs(input);
    let output_rms_dbfs = rms_dbfs(output);
    let attenuation_db = (input_rms_dbfs - output_rms_dbfs).max(0.0);
    let peak = peak_dbfs(output);
    let vad_clean = if vad_speech_prob.is_finite() {
        vad_speech_prob.clamp(0.0, 1.0)
    } else {
        0.0
    };
    AudioMetrics {
        input_rms_dbfs,
        output_rms_dbfs,
        attenuation_db,
        peak_dbfs: peak,
        vad_speech_prob: vad_clean,
    }
}
