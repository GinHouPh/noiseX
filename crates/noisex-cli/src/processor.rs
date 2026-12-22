use core::f32::consts::PI;
use core::sync::atomic::Ordering;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use noisex_audio::AdaptiveResampler;
use noisex_core::{EngineError, EngineErrorCode, RxChannelMode};
use noisex_dsp::{
    dbfs_to_linear, downmix_to_mono, linear_to_dbfs, sanitize_sample, AtomicDspParams,
    DenoiserProfile, DspChain, FRAME_SAMPLES_48K, INTERNAL_DSP_SAMPLE_RATE_HZ, SILENCE_FLOOR_DBFS,
    SILENCE_FLOOR_LINEAR,
};
use serde::{Deserialize, Serialize};

/// Maximum input WAV file size (`1 GB`, `security_model.md`).
pub const MAX_WAV_FILE_BYTES: u64 = 1_073_741_824;

/// Streaming chunk size in input frames (`4096` frames, `O(1)` RAM).
const STREAM_CHUNK_FRAMES: usize = 4096;

/// Summary metrics emitted by `noisex-cli process` (`contracts/api_contracts.md`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessReport {
    pub input_rms_dbfs: f32,
    pub output_rms_dbfs: f32,
    pub noise_floor_reduction_db: f32,
    pub peak_dbfs: f32,
    pub rtf: f32,
    pub frames_processed: u64,
}

/// Summary metrics emitted by `noisex-cli bench` (`contracts/api_contracts.md`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchReport {
    pub profile: String,
    pub channels: usize,
    pub rtf: f32,
    pub target_rtf: f32,
    pub estimated_latency_ms: f32,
    pub target_latency_ms: f32,
    pub zero_nans: bool,
    pub passed: bool,
}

/// Generates a deterministic synthetic noisy-speech WAV fixture (`0` personal voice data).
/// `duration_frames_10ms` specifies duration in 10 ms units (e.g. `250` = `2.5` seconds; `0` = empty 0-frame WAV).
#[cfg(test)]
pub fn write_synthetic_noisy_wav(
    path: &Path,
    sample_rate_hz: u32,
    channels: u16,
    duration_frames_10ms: usize,
) -> Result<(), EngineError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    EngineErrorCode::ErrCliIo,
                    format!("Failed to create fixture directory: {e}"),
                )
            })?;
        }
    }

    let spec = WavSpec {
        channels: channels.clamp(1, 2),
        sample_rate: sample_rate_hz,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };

    let mut writer = WavWriter::create(path, spec).map_err(|e| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!("Failed to create WAV file '{}': {e}", path.display()),
        )
    })?;

    let total_frames = ((sample_rate_hz as usize) * duration_frames_10ms) / 100;
    let sr = sample_rate_hz as f32;
    let mut lcg: u32 = 0x9E37_79B9;

    for frame_idx in 0..total_frames {
        let t = (frame_idx as f32) / sr;
        let speech_active = (0.45..1.25).contains(&t) || (1.65..2.20).contains(&t);

        // Stationary fan noise + 35 Hz desk rumble
        lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = ((lcg >> 9) as f32 / ((1_u32 << 23) as f32)) * 2.0 - 1.0;
        let mut mono = white * 0.065 + 0.040 * (2.0 * PI * 35.0 * t).sin();

        // Broadband mechanical keyboard click burst every 250 ms during non-speech pauses
        let period_samples = (sample_rate_hz as usize) / 4;
        let pos_in_period = if period_samples > 0 {
            frame_idx % period_samples
        } else {
            0
        };
        let click_len = ((sample_rate_hz as usize) * 4) / 1000;
        if !speech_active && pos_in_period < click_len && frame_idx > period_samples {
            lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let burst = ((lcg >> 9) as f32 / ((1_u32 << 23) as f32)) * 2.0 - 1.0;
            let env = (-(pos_in_period as f32) / ((click_len.max(1) as f32) * 0.22)).exp();
            mono += 0.22 * env * burst;
        }

        if speech_active {
            let f0 = 145.0_f32;
            let mut voice = 0.0_f32;
            for h in 1..=14 {
                let fh = f0 * (h as f32);
                if fh < sr * 0.45 {
                    let weight = 1.0 / (h as f32).powf(0.75);
                    voice += weight * (2.0 * PI * fh * t).sin();
                }
            }
            mono += voice * 0.16;
        }

        let clean = mono.clamp(-0.95, 0.95);
        for ch in 0..spec.channels {
            let sample = if spec.channels == 2 && ch == 1 {
                clean * 0.85
            } else {
                clean
            };
            writer.write_sample(sample).map_err(|e| {
                EngineError::new(EngineErrorCode::ErrCliIo, format!("WAV write failure: {e}"))
            })?;
        }
    }

    writer.finalize().map_err(|e| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!("WAV finalize failure: {e}"),
        )
    })
}

fn paths_collide(input: &Path, output: &Path) -> bool {
    if input == output {
        return true;
    }
    match (fs::canonicalize(input), fs::canonicalize(output)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Streams `input_path` through `AdaptiveResampler` + `DspChain` into `output_path` (`US-010`).
pub fn process_wav_file(
    input_path: &Path,
    output_path: &Path,
    profile: DenoiserProfile,
    strength: f32,
    hpf_enabled: bool,
    vad_gate_dbfs: f32,
    rx_mode: RxChannelMode,
) -> Result<ProcessReport, EngineError> {
    if paths_collide(input_path, output_path) {
        return Err(EngineError::new(
            EngineErrorCode::ErrCliIo,
            "Input and output WAV paths must not point to the same file.",
        ));
    }

    let meta = fs::metadata(input_path).map_err(|e| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!(
                "File I/O error: cannot read input WAV '{}': {e}",
                input_path.display()
            ),
        )
    })?;

    if meta.len() > MAX_WAV_FILE_BYTES {
        return Err(EngineError::new(
            EngineErrorCode::ErrCliIo,
            "Input WAV file exceeds maximum allowed 1 GB limit.",
        ));
    }

    let mut reader = WavReader::open(input_path).map_err(|e| {
        EngineError::new(
            EngineErrorCode::ErrInvalidWav,
            format!(
                "Unsupported or corrupted WAV file '{}': {e}",
                input_path.display()
            ),
        )
    })?;

    let in_spec = reader.spec();
    if in_spec.channels == 0 || in_spec.channels > 8 || in_spec.sample_rate < 8_000 {
        return Err(EngineError::new(
            EngineErrorCode::ErrInvalidWav,
            format!(
                "Unsupported WAV format ({} ch @ {} Hz).",
                in_spec.channels, in_spec.sample_rate
            ),
        ));
    }

    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| {
                EngineError::new(
                    EngineErrorCode::ErrCliIo,
                    format!("Cannot create output directory: {e}"),
                )
            })?;
        }
    }

    let out_spec = WavSpec {
        channels: in_spec.channels,
        sample_rate: in_spec.sample_rate,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };
    let mut writer = WavWriter::create(output_path, out_spec).map_err(|e| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!(
                "Cannot open output WAV '{}' for writing: {e}",
                output_path.display()
            ),
        )
    })?;

    // Configure DSP parameters (`DR-007` clamped inside `AtomicDspParams::snapshot`).
    let params = Arc::new(AtomicDspParams::default());
    params
        .profile_is_max
        .store(matches!(profile, DenoiserProfile::Max), Ordering::Relaxed);
    params.strength.store(strength);
    params.hpf_enabled.store(hpf_enabled, Ordering::Relaxed);
    params.vad_gate_threshold_dbfs.store(vad_gate_dbfs);

    let in_channels = in_spec.channels as usize;
    let dual_stereo = in_channels == 2 && matches!(rx_mode, RxChannelMode::DualStereo);
    let dsp_channels = if dual_stereo { 2_usize } else { 1_usize };

    let mut chain_l = DspChain::new(Arc::clone(&params));
    chain_l.warm_up_current_thread();
    let mut chain_r = if dual_stereo {
        let mut r = DspChain::new(Arc::clone(&params));
        r.warm_up_current_thread();
        Some(r)
    } else {
        None
    };

    let needs_resample = in_spec.sample_rate != INTERNAL_DSP_SAMPLE_RATE_HZ;
    let mut to_48k = if needs_resample {
        Some(
            AdaptiveResampler::new(
                in_spec.sample_rate,
                INTERNAL_DSP_SAMPLE_RATE_HZ,
                dsp_channels,
                STREAM_CHUNK_FRAMES * 2,
                240,
            )
            .map_err(|e| EngineError::new(EngineErrorCode::ErrInvalidWav, e.to_string()))?,
        )
    } else {
        None
    };
    let mut from_48k = if needs_resample {
        Some(
            AdaptiveResampler::new(
                INTERNAL_DSP_SAMPLE_RATE_HZ,
                in_spec.sample_rate,
                dsp_channels,
                STREAM_CHUNK_FRAMES * 4,
                240,
            )
            .map_err(|e| EngineError::new(EngineErrorCode::ErrInvalidWav, e.to_string()))?,
        )
    } else {
        None
    };

    let t0 = Instant::now();
    let mut frames_processed = 0_u64;
    let mut total_in_sq = 0.0_f64;
    let mut total_out_sq = 0.0_f64;
    let mut total_measured_samples = 0_u64;
    let mut max_peak_lin = 0.0_f32;

    let mut noise_in_sq = 0.0_f64;
    let mut noise_out_sq = 0.0_f64;
    let mut noise_frames_count = 0_u64;
    let mut dsp_frame_counter = 0_u64;

    let mut raw_chunk = Vec::with_capacity(STREAM_CHUNK_FRAMES * in_channels);
    let mut dsp_in_fifo: Vec<f32> = Vec::with_capacity(STREAM_CHUNK_FRAMES * 4 * dsp_channels);
    let mut resample_scratch = vec![0.0_f32; STREAM_CHUNK_FRAMES * 8 * dsp_channels];
    let mut dsp_out_batch: Vec<f32> = Vec::with_capacity(STREAM_CHUNK_FRAMES * 4 * dsp_channels);
    let mut out_resample_scratch = vec![0.0_f32; STREAM_CHUNK_FRAMES * 8 * dsp_channels];

    loop {
        let read_samples = read_next_f32_chunk(
            &mut reader,
            in_spec,
            STREAM_CHUNK_FRAMES * in_channels,
            &mut raw_chunk,
        )?;
        if read_samples == 0 {
            break;
        }
        let chunk_frames = read_samples / in_channels;
        frames_processed += chunk_frames as u64;

        for &s in &raw_chunk[..(chunk_frames * in_channels)] {
            let clean = sanitize_sample(s);
            total_in_sq += (clean as f64) * (clean as f64);
        }

        // Convert channel topology (`CR-001` downmix if not DualStereo).
        let routed_chunk: Vec<f32> = if dual_stereo {
            raw_chunk[..(chunk_frames * 2)].to_vec()
        } else if in_channels == 1 {
            raw_chunk[..chunk_frames].to_vec()
        } else {
            let mut mono = vec![0.0_f32; chunk_frames];
            downmix_to_mono(
                &raw_chunk[..(chunk_frames * in_channels)],
                in_channels,
                &mut mono,
            );
            mono
        };

        if let Some(resampler) = to_48k.as_mut() {
            let written = resampler.process_interleaved(&routed_chunk, &mut resample_scratch);
            dsp_in_fifo.extend_from_slice(&resample_scratch[..written]);
        } else {
            dsp_in_fifo.extend_from_slice(&routed_chunk);
        }

        dsp_out_batch.clear();
        let step_samples = FRAME_SAMPLES_48K * dsp_channels;
        let mut offset = 0_usize;
        while offset + step_samples <= dsp_in_fifo.len() {
            if dual_stereo {
                let mut left = [0.0_f32; FRAME_SAMPLES_48K];
                let mut right = [0.0_f32; FRAME_SAMPLES_48K];
                for i in 0..FRAME_SAMPLES_48K {
                    left[i] = dsp_in_fifo[offset + i * 2];
                    right[i] = dsp_in_fifo[offset + i * 2 + 1];
                }
                let m_l = chain_l.process_frame_48k(&mut left);
                let m_r = chain_r
                    .as_mut()
                    .expect("right channel chain present")
                    .process_frame_48k(&mut right);

                dsp_frame_counter += 1;
                if dsp_frame_counter > 20
                    && m_l.vad_speech_prob < 0.35
                    && m_r.vad_speech_prob < 0.35
                {
                    let in_l = dbfs_to_linear(m_l.input_rms_dbfs) as f64;
                    let out_l = dbfs_to_linear(m_l.output_rms_dbfs) as f64;
                    noise_in_sq += in_l * in_l;
                    noise_out_sq += out_l * out_l;
                    noise_frames_count += 1;
                }

                for i in 0..FRAME_SAMPLES_48K {
                    dsp_out_batch.push(left[i]);
                    dsp_out_batch.push(right[i]);
                }
            } else {
                let mut mono_frame = [0.0_f32; FRAME_SAMPLES_48K];
                mono_frame.copy_from_slice(&dsp_in_fifo[offset..(offset + FRAME_SAMPLES_48K)]);
                let m = chain_l.process_frame_48k(&mut mono_frame);

                dsp_frame_counter += 1;
                if dsp_frame_counter > 20 && m.vad_speech_prob < 0.35 {
                    let in_lin = dbfs_to_linear(m.input_rms_dbfs) as f64;
                    let out_lin = dbfs_to_linear(m.output_rms_dbfs) as f64;
                    noise_in_sq += in_lin * in_lin;
                    noise_out_sq += out_lin * out_lin;
                    noise_frames_count += 1;
                }

                dsp_out_batch.extend_from_slice(&mono_frame);
            }
            offset += step_samples;
        }
        if offset > 0 {
            dsp_in_fifo.drain(0..offset);
        }

        let out_slice: &[f32] = if let Some(resampler) = from_48k.as_mut() {
            let written = resampler.process_interleaved(&dsp_out_batch, &mut out_resample_scratch);
            &out_resample_scratch[..written]
        } else {
            &dsp_out_batch
        };

        let out_frames = out_slice.len() / dsp_channels;
        for f in 0..out_frames {
            for c in 0..in_channels {
                let sample = if dual_stereo {
                    sanitize_sample(out_slice[f * 2 + c])
                } else {
                    sanitize_sample(out_slice[f])
                };
                total_out_sq += (sample as f64) * (sample as f64);
                total_measured_samples += 1;
                let a = sample.abs();
                if a > max_peak_lin {
                    max_peak_lin = a;
                }
                writer.write_sample(sample).map_err(|e| {
                    EngineError::new(EngineErrorCode::ErrCliIo, format!("WAV write error: {e}"))
                })?;
            }
        }
    }

    writer.finalize().map_err(|e| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!("WAV finalize error: {e}"),
        )
    })?;

    let wall_secs = t0.elapsed().as_secs_f64();
    if frames_processed == 0 {
        return Ok(ProcessReport {
            input_rms_dbfs: SILENCE_FLOOR_DBFS,
            output_rms_dbfs: SILENCE_FLOOR_DBFS,
            noise_floor_reduction_db: 0.0,
            peak_dbfs: SILENCE_FLOOR_DBFS,
            rtf: 0.0,
            frames_processed: 0,
        });
    }

    let in_total_samples = (frames_processed * (in_channels as u64)).max(1) as f64;
    let in_rms = (total_in_sq / in_total_samples).sqrt() as f32;
    let out_rms = if total_measured_samples > 0 {
        (total_out_sq / (total_measured_samples as f64)).sqrt() as f32
    } else {
        0.0
    };

    let input_rms_dbfs = linear_to_dbfs(in_rms);
    let output_rms_dbfs = linear_to_dbfs(out_rms);
    let peak_dbfs = linear_to_dbfs(max_peak_lin);

    let noise_floor_reduction_db = if noise_frames_count > 0 {
        let n_in = ((noise_in_sq / (noise_frames_count as f64)).sqrt()) as f32;
        let n_out = ((noise_out_sq / (noise_frames_count as f64)).sqrt())
            .max(SILENCE_FLOOR_LINEAR as f64) as f32;
        (20.0 * (n_in / n_out).log10()).max(0.0)
    } else {
        (input_rms_dbfs - output_rms_dbfs).max(0.0)
    };

    let audio_duration_secs = (frames_processed as f64) / (in_spec.sample_rate as f64);
    let rtf = if audio_duration_secs > 0.0 {
        (wall_secs / audio_duration_secs) as f32
    } else {
        0.0
    };

    Ok(ProcessReport {
        input_rms_dbfs,
        output_rms_dbfs,
        noise_floor_reduction_db,
        peak_dbfs,
        rtf,
        frames_processed,
    })
}

fn read_next_f32_chunk(
    reader: &mut WavReader<std::io::BufReader<fs::File>>,
    spec: WavSpec,
    max_samples: usize,
    out: &mut Vec<f32>,
) -> Result<usize, EngineError> {
    out.clear();
    match spec.sample_format {
        SampleFormat::Float => {
            for sample_res in reader.samples::<f32>().take(max_samples) {
                let s = sample_res.map_err(|e| {
                    EngineError::new(
                        EngineErrorCode::ErrInvalidWav,
                        format!("Corrupted float WAV sample data: {e}"),
                    )
                })?;
                out.push(sanitize_sample(s));
            }
        }
        SampleFormat::Int => {
            let bits = spec.bits_per_sample.clamp(8, 32);
            let scale = ((1_i64 << (bits - 1)) - 1).max(1) as f32;
            for sample_res in reader.samples::<i32>().take(max_samples) {
                let s = sample_res.map_err(|e| {
                    EngineError::new(
                        EngineErrorCode::ErrInvalidWav,
                        format!("Corrupted integer WAV sample data: {e}"),
                    )
                })?;
                out.push(sanitize_sample((s as f32) / scale).clamp(-1.0, 1.0));
            }
        }
    }
    Ok(out.len())
}

/// Benchmarks `profile` across `channels` (`1..=3`) for `duration_secs` (`1..=60`) (`NFR-001`, `NFR-004`).
pub fn run_benchmark(
    profile: DenoiserProfile,
    channels: usize,
    duration_secs: usize,
    optional_wav: Option<&Path>,
) -> Result<BenchReport, EngineError> {
    if !(1..=3).contains(&channels) || !(1..=60).contains(&duration_secs) {
        return Err(EngineError::new(
            EngineErrorCode::ErrCliIo,
            "Benchmark requires channels in 1..=3 and duration_secs in 1..=60.",
        ));
    }

    let params = Arc::new(AtomicDspParams::default());
    params
        .profile_is_max
        .store(matches!(profile, DenoiserProfile::Max), Ordering::Relaxed);
    params.strength.store(1.0);

    let mut chains: Vec<DspChain> = (0..channels)
        .map(|_| {
            let mut c = DspChain::new(Arc::clone(&params));
            c.warm_up_current_thread();
            c
        })
        .collect();

    let total_frames = duration_secs * 100; // 100 x 10 ms frames per second
    let corpus_frames = build_benchmark_corpus_48k(optional_wav)?;

    let mut zero_nans = true;
    let t0 = Instant::now();
    for frame_idx in 0..total_frames {
        let template = &corpus_frames[frame_idx % corpus_frames.len()];
        for chain in &mut chains {
            let mut buf = *template;
            let _ = chain.process_frame_48k(&mut buf);
            if buf.iter().any(|x| !x.is_finite()) {
                zero_nans = false;
            }
        }
    }
    let elapsed_secs = t0.elapsed().as_secs_f64();

    // Per-channel RTF (`NFR-004`: <= 0.05 Eco, <= 0.20 Max per 48 kHz mono channel).
    let per_channel_rtf = (elapsed_secs / ((duration_secs * channels) as f64)) as f32;
    let target_rtf = match profile {
        DenoiserProfile::Eco => 0.05,
        DenoiserProfile::Max => 0.20,
    };

    // CR-005 End-to-End Pipeline Latency at 48 kHz WASAPI Low-Latency (192-frame 4.0 ms capture/render
    // + 0.0 ms immediate-wake input_ring + active DSP latency + 240-frame 5.0 ms output_ring midpoint):
    let dsp_latency_ms =
        (chains[0].active_latency_samples() as f32) / (INTERNAL_DSP_SAMPLE_RATE_HZ as f32) * 1000.0;
    let estimated_latency_ms = 4.0 + 0.0 + dsp_latency_ms + 5.0 + 4.0;
    let target_latency_ms = match profile {
        DenoiserProfile::Eco => 25.0,
        DenoiserProfile::Max => 35.0,
    };

    let passed =
        zero_nans && per_channel_rtf <= target_rtf && estimated_latency_ms <= target_latency_ms;
    let profile_str = match profile {
        DenoiserProfile::Eco => "eco".to_string(),
        DenoiserProfile::Max => "max".to_string(),
    };

    Ok(BenchReport {
        profile: profile_str,
        channels,
        rtf: per_channel_rtf,
        target_rtf,
        estimated_latency_ms,
        target_latency_ms,
        zero_nans,
        passed,
    })
}

/// Builds a 200-frame (2.0s @ 48 kHz) conversational voice-call benchmark corpus (either loaded
/// from `optional_wav` or synthesized with realistic 50% active noisy speech utterances + 50%
/// listening pauses matching two-way voice call duty cycle).
fn build_benchmark_corpus_48k(
    optional_wav: Option<&Path>,
) -> Result<Vec<[f32; FRAME_SAMPLES_48K]>, EngineError> {
    if let Some(wav_path) = optional_wav {
        let mut reader = WavReader::open(wav_path).map_err(|e| {
            EngineError::new(
                EngineErrorCode::ErrInvalidWav,
                format!("Invalid benchmark input WAV '{}': {e}", wav_path.display()),
            )
        })?;
        let spec = reader.spec();
        let ch = (spec.channels.max(1)) as usize;
        let mut raw = Vec::new();
        let _ = read_next_f32_chunk(&mut reader, spec, 48_000 * 10 * ch, &mut raw)?;
        let mono_len = raw.len() / ch;
        let mut mono = vec![0.0_f32; mono_len];
        downmix_to_mono(&raw, ch, &mut mono);

        let mut frames = Vec::new();
        for chunk in mono.chunks_exact(FRAME_SAMPLES_48K) {
            let mut arr = [0.0_f32; FRAME_SAMPLES_48K];
            arr.copy_from_slice(chunk);
            frames.push(arr);
        }
        if !frames.is_empty() {
            return Ok(frames);
        }
    }

    let num_frames = 200_usize;
    let sr = INTERNAL_DSP_SAMPLE_RATE_HZ as f32;
    let mut frames = Vec::with_capacity(num_frames);
    let mut lcg: u32 = 0x517C_C1B7;

    for f_idx in 0..num_frames {
        let mut arr = [0.0_f32; FRAME_SAMPLES_48K];
        // Two-way voice call duty cycle: speaker active during first half of each 1.0s cadence,
        // listening pause during second half.
        let active_turn = (f_idx % 100) < 50;
        if active_turn {
            for (i, s) in arr.iter_mut().enumerate() {
                let sample_n = f_idx * FRAME_SAMPLES_48K + i;
                let t = (sample_n as f32) / sr;
                lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (((lcg >> 9) as f32 / ((1_u32 << 23) as f32)) * 2.0 - 1.0) * 0.04;
                let voice =
                    0.18 * (2.0 * PI * 180.0 * t).sin() + 0.07 * (2.0 * PI * 900.0 * t).sin();
                *s = voice + noise;
            }
        }
        frames.push(arr);
    }

    Ok(frames)
}
