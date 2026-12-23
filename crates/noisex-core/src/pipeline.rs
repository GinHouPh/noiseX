#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use noisex_audio::{
    create_spsc_audio_ring, ActiveStreamHandle, AdaptiveResampler, AudioBackend, AudioEndpointInfo,
    EndpointDirection, MmcssGuard, SpscAudioConsumer, StreamOpenParams,
};
use noisex_dsp::{
    downmix_to_mono, AtomicDspParams, DspChain, FRAME_SAMPLES_48K, INTERNAL_DSP_SAMPLE_RATE_HZ,
};

use crate::config::{
    EndpointRef, PipelineEndpointConfig, PipelineId, PipelineStatus, RxChannelMode,
};
use crate::error::{EngineError, EngineErrorCode};
use crate::telemetry::LivePipelineTelemetry;

/// Bounded device-sample staging per worker iteration (`8192` interleaved samples).
const WORKER_SCRATCH_SAMPLES: usize = 8192;

/// Pops one render period from the device-channel output ring into `data` (`TASK-030`).
///
/// The output ring always holds `out_channels`-interleaved device samples (the
/// worker converts DSP→device before pushing), so every pop size must be
/// expressed in device samples — never DSP samples. Returns how many samples
/// of `data` were written (`0` with silence for exotic channel counts).
fn pop_render_samples(
    consumer: &mut SpscAudioConsumer,
    data: &mut [f32],
    dsp_channels: usize,
    out_channels: usize,
    scratch: &mut [f32],
) -> usize {
    if dsp_channels == out_channels {
        consumer.pop_interleaved_or_silence(data)
    } else if dsp_channels == 1 && out_channels == 2 {
        // Ring holds stereo device frames: pop the full `frames * 2` samples.
        let need = ((data.len() / 2) * 2).min(scratch.len());
        let _ = consumer.pop_interleaved_or_silence(&mut scratch[..need]);
        data[..need].copy_from_slice(&scratch[..need]);
        data[need..].fill(0.0);
        need
    } else if dsp_channels == 2 && out_channels == 1 {
        // Ring already holds downmixed mono device samples: pop them directly.
        consumer.pop_interleaved_or_silence(data)
    } else {
        data.fill(0.0);
        0
    }
}

/// RAII handle owning one live `AudioPipeline` (`WF-001`): input/output OS streams + MMCSS worker thread.
pub struct AudioPipelineHandle {
    stop_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    input_stream: Option<ActiveStreamHandle>,
    output_stream: Option<ActiveStreamHandle>,
    telemetry: Arc<LivePipelineTelemetry>,
}

impl AudioPipelineHandle {
    /// Returns the shared wait-free live telemetry cell for this pipeline.
    pub fn telemetry(&self) -> Arc<LivePipelineTelemetry> {
        Arc::clone(&self.telemetry)
    }

    /// Signals the MMCSS worker to stop, joins it, then drops OS audio streams (`WF-001`).
    pub fn stop(mut self) {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        drop(self.input_stream.take());
        drop(self.output_stream.take());
        self.telemetry.set_status(PipelineStatus::Stopped);
    }
}

impl Drop for AudioPipelineHandle {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Factory starting real-time `AudioPipeline` instances (`ADR-002`, `ADR-004`).
pub struct AudioPipeline;

impl AudioPipeline {
    /// Starts one unidirectional pipeline: capture callback -> input ring -> MMCSS DSP worker
    /// (resample -> `DspChain`) -> output ring -> render callback.
    pub fn start(
        backend: Arc<dyn AudioBackend>,
        pipeline_id: PipelineId,
        pair: &PipelineEndpointConfig,
        catalog: &[AudioEndpointInfo],
        params: Arc<AtomicDspParams>,
        rx_mode: RxChannelMode,
        apply_tx_mute: bool,
    ) -> Result<AudioPipelineHandle, EngineError> {
        let in_ref = pair.input_device.as_ref().ok_or_else(missing_device)?;
        let out_ref = pair.output_device.as_ref().ok_or_else(missing_device)?;

        let in_info = resolve(catalog, in_ref, EndpointDirection::Input)?;
        let out_info = resolve(catalog, out_ref, EndpointDirection::Output)?;

        let in_channels = in_info.max_channels.max(1) as usize;
        let out_channels = out_info.max_channels.max(1) as usize;
        let dsp_channels = match pipeline_id {
            PipelineId::OutboundTx => 1_usize,
            PipelineId::InboundRx => match rx_mode {
                RxChannelMode::MonoCentered => 1,
                RxChannelMode::DualStereo => {
                    if in_channels >= 2 {
                        2
                    } else {
                        1
                    }
                }
            },
        };

        let buffer_frames = pair.preferred_buffer_frames.unwrap_or(192).clamp(64, 2048);
        let in_params = StreamOpenParams {
            host: in_ref.host,
            device_id: in_ref.device_id.clone(),
            display_name: in_ref.display_name.clone(),
            preferred_buffer_frames: buffer_frames,
            asio_channel_index: in_ref.asio_channel_index,
        };
        let out_params = StreamOpenParams {
            host: out_ref.host,
            device_id: out_ref.device_id.clone(),
            display_name: out_ref.display_name.clone(),
            preferred_buffer_frames: buffer_frames,
            asio_channel_index: out_ref.asio_channel_index,
        };

        const TARGET_MIDPOINT_FRAMES: usize = 720; // 15.0 ms @ 48 kHz (`CR-004`, > 1 WASAPI period)
        let (mut in_producer, in_consumer, in_ring_telemetry) =
            create_spsc_audio_ring(8192, in_channels, TARGET_MIDPOINT_FRAMES);
        let (out_producer, mut out_consumer, out_ring_telemetry) =
            create_spsc_audio_ring(8192, out_channels, TARGET_MIDPOINT_FRAMES);

        let telemetry = Arc::new(LivePipelineTelemetry::new());
        telemetry.set_status(PipelineStatus::Starting);
        let stop_flag = Arc::new(AtomicBool::new(false));

        // --- Input capture stream: callback only pushes into wait-free producer (`DR-005`). ---
        let err_telemetry_in = Arc::clone(&telemetry);
        let stop_in = Arc::clone(&stop_flag);
        let input_stream = backend
            .open_input_stream(
                &in_params,
                Box::new(move |samples: &[f32], _channels: u16| {
                    let _ = in_producer.push_interleaved(samples);
                }),
                Box::new(move |_msg: String| {
                    err_telemetry_in.set_status(PipelineStatus::DegradedDeviceLost);
                    stop_in.store(true, Ordering::Release);
                }),
            )
            .map_err(map_backend_err)?;
        let negotiated_in = input_stream.negotiated();
        let in_sr = negotiated_in.sample_rate_hz.max(1);

        // --- Output render stream: callback only pops from wait-free consumer (`DR-005`). ---
        let err_telemetry_out = Arc::clone(&telemetry);
        let stop_out = Arc::clone(&stop_flag);
        let mut render_scratch = vec![0.0_f32; WORKER_SCRATCH_SAMPLES];
        let output_stream = backend
            .open_output_stream(
                &out_params,
                Box::new(move |data: &mut [f32], _channels: u16| {
                    let _ = pop_render_samples(
                        &mut out_consumer,
                        data,
                        dsp_channels,
                        out_channels,
                        &mut render_scratch,
                    );
                }),
                Box::new(move |_msg: String| {
                    err_telemetry_out.set_status(PipelineStatus::DegradedDeviceLost);
                    stop_out.store(true, Ordering::Release);
                }),
            )
            .map_err(map_backend_err)?;
        let negotiated_out = output_stream.negotiated();
        let out_sr = negotiated_out.sample_rate_hz.max(1);

        telemetry.sample_rate_in_hz.store(in_sr, Ordering::Relaxed);
        telemetry
            .sample_rate_out_hz
            .store(out_sr, Ordering::Relaxed);

        // --- MMCSS DSP worker thread (owns resamplers + DspChains exclusively, zero locks). ---
        let worker_stop = Arc::clone(&stop_flag);
        let worker_telemetry = Arc::clone(&telemetry);
        let worker_join = thread::Builder::new()
            .name(match pipeline_id {
                PipelineId::OutboundTx => "noisex-dsp-tx".to_string(),
                PipelineId::InboundRx => "noisex-dsp-rx".to_string(),
            })
            .spawn(move || {
                let _mmcss = MmcssGuard::enter_pro_audio();
                run_worker(
                    in_consumer,
                    out_producer,
                    in_ring_telemetry,
                    out_ring_telemetry,
                    params,
                    worker_stop,
                    worker_telemetry,
                    in_channels,
                    out_channels,
                    dsp_channels,
                    in_sr,
                    out_sr,
                    negotiated_in.buffer_frames,
                    negotiated_out.buffer_frames,
                    apply_tx_mute && matches!(pipeline_id, PipelineId::OutboundTx),
                );
            })
            .map_err(|e| {
                EngineError::new(
                    EngineErrorCode::ErrEndpointOpenFailed,
                    format!("Failed to spawn MMCSS DSP worker: {e}"),
                )
            })?;

        telemetry.set_status(PipelineStatus::Running);

        Ok(AudioPipelineHandle {
            stop_flag,
            worker: Some(worker_join),
            input_stream: Some(input_stream),
            output_stream: Some(output_stream),
            telemetry,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn run_worker(
    mut in_consumer: noisex_audio::SpscAudioConsumer,
    mut out_producer: noisex_audio::SpscAudioProducer,
    in_ring_telemetry: Arc<noisex_audio::RingTelemetry>,
    out_ring_telemetry: Arc<noisex_audio::RingTelemetry>,
    params: Arc<AtomicDspParams>,
    stop_flag: Arc<AtomicBool>,
    telemetry: Arc<LivePipelineTelemetry>,
    in_channels: usize,
    out_channels: usize,
    dsp_channels: usize,
    in_sr: u32,
    out_sr: u32,
    in_buffer_frames: u32,
    out_buffer_frames: u32,
    apply_tx_mute: bool,
) {
    let mut chain_l = DspChain::new(Arc::clone(&params));
    chain_l.warm_up_current_thread();
    let mut chain_r = if dsp_channels == 2 {
        let mut r = DspChain::new(Arc::clone(&params));
        r.warm_up_current_thread();
        Some(r)
    } else {
        None
    };

    let mut in_resampler = AdaptiveResampler::new(
        in_sr,
        INTERNAL_DSP_SAMPLE_RATE_HZ,
        dsp_channels,
        WORKER_SCRATCH_SAMPLES,
        720,
    )
    .expect("input adaptive resampler");
    let mut out_resampler = if out_sr != INTERNAL_DSP_SAMPLE_RATE_HZ {
        Some(
            AdaptiveResampler::new(
                INTERNAL_DSP_SAMPLE_RATE_HZ,
                out_sr,
                dsp_channels,
                WORKER_SCRATCH_SAMPLES * 2,
                720,
            )
            .expect("output adaptive resampler"),
        )
    } else {
        None
    };

    let mut in_scratch = vec![0.0_f32; WORKER_SCRATCH_SAMPLES];
    let mut dsp_scratch = vec![0.0_f32; WORKER_SCRATCH_SAMPLES];
    let mut resampled_scratch = vec![0.0_f32; WORKER_SCRATCH_SAMPLES * 2];
    let mut out_resampled_scratch = vec![0.0_f32; WORKER_SCRATCH_SAMPLES * 2];
    let mut frame_fifo: Vec<f32> = Vec::with_capacity(WORKER_SCRATCH_SAMPLES * 2);
    let mut out_fifo: Vec<f32> = Vec::with_capacity(WORKER_SCRATCH_SAMPLES * 2);

    let frame_samples = FRAME_SAMPLES_48K * dsp_channels;
    let mut tick: u64 = 0;
    let mut smoothed_rtf = 0.0_f32;

    while !stop_flag.load(Ordering::Acquire) {
        let avail_samples = in_consumer.pop_available_interleaved(&mut in_scratch);
        if avail_samples == 0 {
            thread::sleep(Duration::from_millis(1));
            continue;
        }
        let in_frames = avail_samples / in_channels;

        // Downmix / channel-convert device samples to DSP channel topology (`CR-001`).
        if dsp_channels == in_channels {
            let n = (in_frames * dsp_channels).min(dsp_scratch.len());
            dsp_scratch[..n].copy_from_slice(&in_scratch[..n]);
        } else if dsp_channels == 1 {
            let n = in_frames.min(dsp_scratch.len());
            downmix_to_mono(
                &in_scratch[..avail_samples],
                in_channels,
                &mut dsp_scratch[..n],
            );
        } else if in_channels == 1 {
            let n = in_frames.min(dsp_scratch.len() / 2);
            for f in 0..n {
                let v = in_scratch[f];
                dsp_scratch[f * 2] = v;
                dsp_scratch[f * 2 + 1] = v;
            }
        } else {
            // DSP stereo from >2ch device: take first two channels.
            let n = in_frames.min(dsp_scratch.len() / 2);
            for f in 0..n {
                dsp_scratch[f * 2] = in_scratch[f * in_channels];
                dsp_scratch[f * 2 + 1] = in_scratch[f * in_channels + 1];
            }
        }
        let dsp_in_samples = in_frames * dsp_channels;

        // PI drift control every 20 ms (every 2nd drain iteration approximates the control tick).
        tick += 1;
        if tick.is_multiple_of(2) {
            let ppm = in_resampler.update_from_ring_fill(out_producer.available_frames());
            telemetry.drift_ppm.store(ppm);
        }

        let resampled_count = in_resampler
            .process_interleaved(&dsp_scratch[..dsp_in_samples], &mut resampled_scratch);
        frame_fifo.extend_from_slice(&resampled_scratch[..resampled_count]);

        // Process every complete 480-sample DSP frame now available.
        let mut offset = 0_usize;
        while offset + frame_samples <= frame_fifo.len() {
            let frame_start = Instant::now();
            let (in_rms, out_rms, atten, vad) = if dsp_channels == 1 {
                let mut mono = [0.0_f32; FRAME_SAMPLES_48K];
                mono.copy_from_slice(&frame_fifo[offset..(offset + FRAME_SAMPLES_48K)]);
                let m = chain_l.process_frame_48k(&mut mono);
                // DR-010: TX Mute renders silence regardless of bypass blend.
                let frame_muted = apply_tx_mute && params.tx_mute.load(Ordering::Relaxed);
                if frame_muted {
                    mono.fill(0.0);
                }
                out_fifo.extend_from_slice(&mono);
                (
                    m.input_rms_dbfs,
                    if frame_muted {
                        -96.0
                    } else {
                        m.output_rms_dbfs
                    },
                    m.attenuation_db,
                    m.vad_speech_prob,
                )
            } else {
                let mut left = [0.0_f32; FRAME_SAMPLES_48K];
                let mut right = [0.0_f32; FRAME_SAMPLES_48K];
                for i in 0..FRAME_SAMPLES_48K {
                    left[i] = frame_fifo[offset + i * 2];
                    right[i] = frame_fifo[offset + i * 2 + 1];
                }
                let ml = chain_l.process_frame_48k(&mut left);
                let mr = chain_r
                    .as_mut()
                    .expect("right DSP chain present in DualStereo")
                    .process_frame_48k(&mut right);
                let frame_muted = apply_tx_mute && params.tx_mute.load(Ordering::Relaxed);
                if frame_muted {
                    left.fill(0.0);
                    right.fill(0.0);
                }
                for i in 0..FRAME_SAMPLES_48K {
                    out_fifo.push(left[i]);
                    out_fifo.push(right[i]);
                }
                (
                    0.5 * (ml.input_rms_dbfs + mr.input_rms_dbfs),
                    if frame_muted {
                        -96.0
                    } else {
                        0.5 * (ml.output_rms_dbfs + mr.output_rms_dbfs)
                    },
                    0.5 * (ml.attenuation_db + mr.attenuation_db),
                    0.5 * (ml.vad_speech_prob + mr.vad_speech_prob),
                )
            };
            let frame_elapsed = frame_start.elapsed().as_secs_f32() / 0.010;
            smoothed_rtf = 0.9 * smoothed_rtf + 0.1 * frame_elapsed;

            telemetry.input_rms_dbfs.store(in_rms);
            telemetry.output_rms_dbfs.store(out_rms);
            telemetry.attenuation_db.store(atten);
            telemetry.vad_speech_prob.store(vad);
            telemetry.dsp_rtf.store(smoothed_rtf);
            telemetry.xrun_count.store(
                in_ring_telemetry.xrun_count() + out_ring_telemetry.xrun_count(),
                Ordering::Relaxed,
            );

            // CR-005 estimated end-to-end latency (ms)
            let dsp_latency_ms = (chain_l.active_latency_samples() as f32)
                / (INTERNAL_DSP_SAMPLE_RATE_HZ as f32)
                * 1000.0;
            let latency_ms = (in_buffer_frames as f32) / (in_sr as f32) * 1000.0
                + (in_consumer.available_frames() as f32) / (in_sr as f32) * 1000.0
                + dsp_latency_ms
                + (out_producer.available_frames() as f32) / (out_sr as f32) * 1000.0
                + (out_buffer_frames as f32) / (out_sr as f32) * 1000.0;
            telemetry.estimated_latency_ms.store(latency_ms);

            offset += frame_samples;
        }
        if offset > 0 {
            frame_fifo.drain(0..offset);
        }

        if !out_fifo.is_empty() {
            if let Some(out_res) = out_resampler.as_mut() {
                let written = out_res.process_interleaved(&out_fifo, &mut out_resampled_scratch);
                let need_frames = written / dsp_channels;
                if out_channels == dsp_channels {
                    let _ = out_producer.push_interleaved(&out_resampled_scratch[..written]);
                } else if dsp_channels == 1 && out_channels == 2 {
                    let mut stereo = vec![0.0_f32; need_frames * 2];
                    for f in 0..need_frames {
                        stereo[f * 2] = out_resampled_scratch[f];
                        stereo[f * 2 + 1] = out_resampled_scratch[f];
                    }
                    let _ = out_producer.push_interleaved(&stereo);
                } else {
                    // Best-effort channel adaptation for exotic endpoint counts.
                    let take = written.min(WORKER_SCRATCH_SAMPLES);
                    let _ = out_producer.push_interleaved(&out_resampled_scratch[..take]);
                }
            } else if out_channels == dsp_channels {
                let _ = out_producer.push_interleaved(&out_fifo);
            } else if dsp_channels == 1 && out_channels == 2 {
                let mut stereo = vec![0.0_f32; out_fifo.len() * 2];
                for (f, &v) in out_fifo.iter().enumerate() {
                    stereo[f * 2] = v;
                    stereo[f * 2 + 1] = v;
                }
                let _ = out_producer.push_interleaved(&stereo);
            } else if dsp_channels == 2 && out_channels == 1 {
                let mut mono = vec![0.0_f32; out_fifo.len() / 2];
                downmix_to_mono(&out_fifo, 2, &mut mono);
                let _ = out_producer.push_interleaved(&mono);
            }
            out_fifo.clear();
        }
    }
}

fn missing_device() -> EngineError {
    EngineError::new(
        EngineErrorCode::ErrMissingDevice,
        "Select both an input and output audio device for the active pipeline.",
    )
}

fn resolve(
    catalog: &[AudioEndpointInfo],
    ep_ref: &EndpointRef,
    direction: EndpointDirection,
) -> Result<AudioEndpointInfo, EngineError> {
    catalog
        .iter()
        .find(|e| {
            e.direction == direction
                && e.host == ep_ref.host
                && (e.device_id == ep_ref.device_id || e.display_name == ep_ref.display_name)
        })
        .cloned()
        .ok_or_else(|| {
            EngineError::new(
                EngineErrorCode::ErrMissingDevice,
                format!(
                    "Audio device '{}' is not currently available.",
                    ep_ref.display_name
                ),
            )
        })
}

fn map_backend_err(err: noisex_audio::AudioBackendError) -> EngineError {
    use noisex_audio::AudioBackendError;
    match err {
        AudioBackendError::AsioUnavailable => EngineError::new(
            EngineErrorCode::ErrAsioUnavailable,
            "ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support).",
        ),
        AudioBackendError::DeviceNotFound(msg) => EngineError::new(
            EngineErrorCode::ErrMissingDevice,
            format!("Audio device not found: {msg}"),
        ),
        AudioBackendError::EndpointOpenFailed(msg) => EngineError::new(
            EngineErrorCode::ErrEndpointOpenFailed,
            format!("Could not open audio device: {msg}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{EndpointRef, PipelineEndpointConfig, PipelineMode};
    use crate::EngineController;
    use noisex_audio::{AudioBackend, MockAudioBackend};
    use std::time::Duration;

    fn sine_samples(frames: usize, freq: f32) -> Vec<f32> {
        (0..frames)
            .map(|n| 0.35 * (2.0 * PI_F32 * freq * (n as f32) / 48_000.0).sin())
            .collect()
    }

    const PI_F32: f32 = core::f32::consts::PI;

    fn endpoint_ref(endpoints: &[AudioEndpointInfo], device_id: &str) -> EndpointRef {
        let info = endpoints
            .iter()
            .find(|e| e.device_id == device_id)
            .expect("endpoint exists");
        EndpointRef::from_info(info)
    }

    #[test]
    fn test_pipeline_tx_and_rx_mono_end_to_end() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.toml");
        let mock = Arc::new(MockAudioBackend::dual_cable_setup());
        let endpoints = mock.list_endpoints(None).expect("list");
        let handle = EngineController::spawn(Box::new((*mock).clone()), cfg_path);

        // Configure RX input (CABLE-B capture) missed by first-run seeding, then Bidirectional.
        handle
            .set_pipeline_endpoints(
                PipelineId::InboundRx,
                PipelineEndpointConfig {
                    input_device: Some(endpoint_ref(&endpoints, "wasapi-cable-b-capture")),
                    output_device: Some(endpoint_ref(&endpoints, "wasapi-headphones-default")),
                    preferred_buffer_frames: Some(192),
                },
            )
            .expect("set rx endpoints");
        handle
            .set_pipeline_mode(PipelineMode::Bidirectional)
            .expect("bidirectional validates with dual cables");

        // --- TX (mono mic -> CABLE-A render, headphones are stereo device) ---
        handle
            .start_engine()
            .expect("start bidirectional pipelines");
        let tx_live = handle.read_telemetry_snapshot();
        assert_eq!(tx_live.outbound_tx.status, PipelineStatus::Running);
        assert_eq!(tx_live.inbound_rx.status, PipelineStatus::Running);

        // Pump 200 ms of sine into the physical mic, then poll the TX render endpoint.
        let sine = sine_samples(480 * 20, 300.0);
        mock.pump_synthetic_input("wasapi-mic-default", &sine);

        let mut tx_buf = vec![0.0_f32; 480 * 2];
        let mut tx_all_zero = true;
        for _ in 0..100 {
            mock.pull_synthetic_output("wasapi-cable-a-render", &mut tx_buf);
            if tx_buf.iter().any(|s| s.abs() > 1.0e-4) {
                tx_all_zero = false;
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            !tx_all_zero,
            "TX pipeline produced no processed output samples"
        );
        assert!(tx_buf.iter().all(|s| s.is_finite()));

        // --- RX MonoCentered: identical stereo in -> identical L/R out ---
        let stereo_in: Vec<f32> = sine_samples(480 * 20, 500.0)
            .iter()
            .flat_map(|&s| [s, s])
            .collect();
        mock.pump_synthetic_input("wasapi-cable-b-capture", &stereo_in);
        let mut rx_buf = vec![0.0_f32; 480 * 2];
        let mut rx_seen = false;
        for _ in 0..100 {
            mock.pull_synthetic_output("wasapi-headphones-default", &mut rx_buf);
            if rx_buf.iter().any(|s| s.abs() > 1.0e-4) {
                rx_seen = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(rx_seen, "RX MonoCentered pipeline produced no output");
        for f in 0..480 {
            assert!(
                (rx_buf[f * 2] - rx_buf[f * 2 + 1]).abs() < 1.0e-3,
                "MonoCentered RX must duplicate mono to L/R equally"
            );
        }

        handle.stop_engine().expect("stop engine");
        let stopped = handle.read_telemetry_snapshot();
        assert_eq!(stopped.outbound_tx.status, PipelineStatus::Stopped);
    }

    // --- TASK-030: render-callback channel-conversion pop sizes (live UAT defect) ---

    #[test]
    fn test_render_pop_mono_to_stereo_consumes_full_frames() {
        let (mut producer, mut consumer, _telemetry) = create_spsc_audio_ring(8192, 2, 240);
        let mut stereo = Vec::with_capacity(480 * 2);
        for f in 0..480 {
            let v = f as f32 / 480.0;
            stereo.push(v);
            stereo.push(v);
        }
        assert_eq!(producer.push_interleaved(&stereo), 960);
        let mut data = vec![0.0_f32; 480 * 2];
        let mut scratch = vec![0.0_f32; 8192];
        let written = pop_render_samples(&mut consumer, &mut data, 1, 2, &mut scratch);
        assert_eq!(written, 960);
        assert_eq!(
            consumer.available_frames(),
            0,
            "mono->stereo render pop must consume the full stereo ring contents"
        );
        for (f, pair) in data.chunks_exact(2).enumerate() {
            let v = f as f32 / 480.0;
            assert!((pair[0] - v).abs() < 1.0e-6);
            assert!((pair[1] - v).abs() < 1.0e-6);
        }
    }

    #[test]
    fn test_render_pop_stereo_to_mono_consumes_exact_frames() {
        let (mut producer, mut consumer, _telemetry) = create_spsc_audio_ring(8192, 1, 240);
        let mono: Vec<f32> = (0..480).map(|f| f as f32 / 480.0).collect();
        assert_eq!(producer.push_interleaved(&mono), 480);
        let mut data = vec![0.0_f32; 480];
        let mut scratch = vec![0.0_f32; 8192];
        let written = pop_render_samples(&mut consumer, &mut data, 2, 1, &mut scratch);
        assert_eq!(written, 480);
        assert_eq!(
            consumer.available_frames(),
            0,
            "stereo->mono render pop must consume exactly the mono ring contents"
        );
        for (f, &s) in data.iter().enumerate() {
            assert!((s - f as f32 / 480.0).abs() < 1.0e-6);
        }
    }

    #[test]
    fn test_render_pop_equal_channels_passthrough() {
        let (mut producer, mut consumer, _telemetry) = create_spsc_audio_ring(8192, 2, 240);
        let mut stereo = Vec::with_capacity(480 * 2);
        for f in 0..480 {
            stereo.push(f as f32 / 1000.0);
            stereo.push(-(f as f32) / 1000.0);
        }
        assert_eq!(producer.push_interleaved(&stereo), 960);
        let mut data = vec![0.0_f32; 480 * 2];
        let mut scratch = vec![0.0_f32; 8192];
        let written = pop_render_samples(&mut consumer, &mut data, 2, 2, &mut scratch);
        assert_eq!(written, 960);
        assert_eq!(consumer.available_frames(), 0);
        assert_eq!(data, stereo);
    }
}
