#![forbid(unsafe_code)]

use std::sync::mpsc;
use std::thread;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, Device, Host, SampleFormat, StreamConfig, SupportedBufferSize};

use crate::backend::{
    detect_virtual_cable_group, ActiveStreamHandle, AudioBackend, AudioBackendError,
    AudioEndpointInfo, AudioHostKind, EndpointDirection, InputSamplesCallback,
    NegotiatedStreamInfo, OutputRenderCallback, StreamErrorCallback, StreamOpenParams,
};

const MAX_CALLBACK_SAMPLES: usize = 8192;

/// Native Windows `cpal` Audio Backend supporting WASAPI Shared Low-Latency (`192`-frame = `4.0 ms`
/// preferred period) and optional feature-gated Steinberg ASIO (`--features asio`, `ADR-004`).
#[derive(Debug, Default, Clone)]
pub struct CpalAudioBackend;

impl CpalAudioBackend {
    /// Constructs a new `CpalAudioBackend`.
    pub const fn new() -> Self {
        Self
    }

    fn instantiate_host(kind: AudioHostKind) -> Result<Host, AudioBackendError> {
        match kind {
            AudioHostKind::Wasapi => cpal::host_from_id(cpal::HostId::Wasapi)
                .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string())),
            AudioHostKind::Asio => Self::instantiate_asio_host(),
        }
    }

    #[cfg(feature = "asio")]
    fn instantiate_asio_host() -> Result<Host, AudioBackendError> {
        cpal::host_from_id(cpal::HostId::Asio).map_err(|_| AudioBackendError::AsioUnavailable)
    }

    #[cfg(not(feature = "asio"))]
    fn instantiate_asio_host() -> Result<Host, AudioBackendError> {
        Err(AudioBackendError::AsioUnavailable)
    }

    fn enumerate_for_host(
        kind: AudioHostKind,
    ) -> Result<Vec<AudioEndpointInfo>, AudioBackendError> {
        let host = Self::instantiate_host(kind)?;
        let default_in_id = host
            .default_input_device()
            .and_then(|d| d.id().ok())
            .map(|id| id.to_string());
        let default_out_id = host
            .default_output_device()
            .and_then(|d| d.id().ok())
            .map(|id| id.to_string());

        let devices = host
            .devices()
            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

        let mut results = Vec::new();
        for dev in devices {
            let dev_id = match dev.id() {
                Ok(id) => id.to_string(),
                Err(_) => continue,
            };
            let display_name = dev.to_string();
            let group = detect_virtual_cable_group(&display_name);
            let is_virtual_cable = group.is_some();

            if let Ok(cfg) = dev.default_input_config() {
                results.push(AudioEndpointInfo {
                    device_id: dev_id.clone(),
                    display_name: display_name.clone(),
                    host: kind,
                    direction: EndpointDirection::Input,
                    default_sample_rate_hz: cfg.sample_rate(),
                    max_channels: cfg.channels().max(1),
                    is_default_os_device: default_in_id.as_deref() == Some(dev_id.as_str()),
                    is_virtual_cable,
                    virtual_cable_group_key: group.clone(),
                });
            }

            if let Ok(cfg) = dev.default_output_config() {
                results.push(AudioEndpointInfo {
                    device_id: dev_id.clone(),
                    display_name,
                    host: kind,
                    direction: EndpointDirection::Output,
                    default_sample_rate_hz: cfg.sample_rate(),
                    max_channels: cfg.channels().max(1),
                    is_default_os_device: default_out_id.as_deref() == Some(dev_id.as_str()),
                    is_virtual_cable,
                    virtual_cable_group_key: group,
                });
            }
        }

        Ok(results)
    }

    fn find_device(
        params: &StreamOpenParams,
        direction: EndpointDirection,
    ) -> Result<Device, AudioBackendError> {
        let host = Self::instantiate_host(params.host)?;
        let devices = host
            .devices()
            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

        for dev in devices {
            let supports_dir = match direction {
                EndpointDirection::Input => dev.default_input_config().is_ok(),
                EndpointDirection::Output => dev.default_output_config().is_ok(),
            };
            if !supports_dir {
                continue;
            }
            let id_matches = dev
                .id()
                .ok()
                .is_some_and(|id| id.to_string() == params.device_id);
            let name_matches =
                !params.display_name.is_empty() && dev.to_string() == params.display_name;
            if id_matches || name_matches {
                return Ok(dev);
            }
        }

        Err(AudioBackendError::DeviceNotFound(format!(
            "{} ({})",
            params.display_name, params.device_id
        )))
    }

    fn select_buffer_size(
        preferred: u32,
        sample_rate: u32,
        supported: &SupportedBufferSize,
    ) -> (BufferSize, u32) {
        let base = preferred.clamp(64, 2048);
        match supported {
            SupportedBufferSize::Range { min, max } if *min <= *max => {
                let clamped = base.clamp(*min, *max);
                (BufferSize::Fixed(clamped), clamped)
            }
            _ => (BufferSize::Default, (sample_rate / 100).max(base)),
        }
    }
}

impl AudioBackend for CpalAudioBackend {
    fn list_endpoints(
        &self,
        host_filter: Option<AudioHostKind>,
    ) -> Result<Vec<AudioEndpointInfo>, AudioBackendError> {
        match host_filter {
            Some(kind) => Self::enumerate_for_host(kind),
            None => {
                let mut list = Self::enumerate_for_host(AudioHostKind::Wasapi)?;
                if self.is_asio_available() {
                    if let Ok(asio_list) = Self::enumerate_for_host(AudioHostKind::Asio) {
                        list.extend(asio_list);
                    }
                }
                Ok(list)
            }
        }
    }

    fn open_input_stream(
        &self,
        params: &StreamOpenParams,
        mut on_samples: InputSamplesCallback,
        mut on_error: StreamErrorCallback,
    ) -> Result<ActiveStreamHandle, AudioBackendError> {
        let params_owned = params.clone();
        let (init_tx, init_rx) =
            mpsc::sync_channel::<Result<NegotiatedStreamInfo, AudioBackendError>>(1);
        let (stop_tx, stop_rx) = mpsc::sync_channel::<()>(1);

        let join_handle = thread::Builder::new()
            .name("noisex-cpal-in".to_string())
            .spawn(move || {
                let open_res =
                    (|| -> Result<(cpal::Stream, NegotiatedStreamInfo), AudioBackendError> {
                        let device = Self::find_device(&params_owned, EndpointDirection::Input)?;
                        let default_cfg = device
                            .default_input_config()
                            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;
                        let channels = default_cfg.channels().max(1);
                        let sample_rate = default_cfg.sample_rate();
                        let (buffer_size, actual_frames) = Self::select_buffer_size(
                            params_owned.preferred_buffer_frames,
                            sample_rate,
                            default_cfg.buffer_size(),
                        );
                        let sample_format = default_cfg.sample_format();
                        let cfg = StreamConfig {
                            channels,
                            sample_rate,
                            buffer_size,
                        };
                        let err_fn = move |err: cpal::Error| {
                            on_error(err.to_string());
                        };

                        // Zero-allocation, zero-mutex callback moving `on_samples` directly (`DR-005`).
                        let stream = match sample_format {
                            SampleFormat::F32 => device
                                .build_input_stream(
                                    cfg,
                                    move |data: &[f32], _| on_samples(data, channels),
                                    err_fn,
                                    None,
                                )
                                .map_err(|e| {
                                    AudioBackendError::EndpointOpenFailed(e.to_string())
                                })?,
                            SampleFormat::I16 => {
                                let mut conv_buf = [0.0_f32; MAX_CALLBACK_SAMPLES];
                                device
                                    .build_input_stream(
                                        cfg,
                                        move |data: &[i16], _| {
                                            for chunk in data.chunks(MAX_CALLBACK_SAMPLES) {
                                                for (dst, &s) in
                                                    conv_buf[..chunk.len()].iter_mut().zip(chunk)
                                                {
                                                    *dst = (s as f32) / 32_768.0;
                                                }
                                                on_samples(&conv_buf[..chunk.len()], channels);
                                            }
                                        },
                                        err_fn,
                                        None,
                                    )
                                    .map_err(|e| {
                                        AudioBackendError::EndpointOpenFailed(e.to_string())
                                    })?
                            }
                            _ => {
                                return Err(AudioBackendError::EndpointOpenFailed(
                                    "unsupported input sample format".to_string(),
                                ));
                            }
                        };

                        stream
                            .play()
                            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

                        Ok((
                            stream,
                            NegotiatedStreamInfo {
                                sample_rate_hz: sample_rate,
                                channels,
                                buffer_frames: actual_frames,
                            },
                        ))
                    })();

                match open_res {
                    Ok((stream, info)) => {
                        let _ = init_tx.send(Ok(info));
                        let _ = stop_rx.recv();
                        drop(stream);
                    }
                    Err(err) => {
                        let _ = init_tx.send(Err(err));
                    }
                }
            })
            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

        let negotiated = init_rx.recv().map_err(|_| {
            AudioBackendError::EndpointOpenFailed("stream thread exited early".into())
        })??;

        Ok(ActiveStreamHandle::new(
            negotiated,
            Box::new(move || {
                let _ = stop_tx.send(());
                let _ = join_handle.join();
            }),
        ))
    }

    fn open_output_stream(
        &self,
        params: &StreamOpenParams,
        mut on_render: OutputRenderCallback,
        mut on_error: StreamErrorCallback,
    ) -> Result<ActiveStreamHandle, AudioBackendError> {
        let params_owned = params.clone();
        let (init_tx, init_rx) =
            mpsc::sync_channel::<Result<NegotiatedStreamInfo, AudioBackendError>>(1);
        let (stop_tx, stop_rx) = mpsc::sync_channel::<()>(1);

        let join_handle = thread::Builder::new()
            .name("noisex-cpal-out".to_string())
            .spawn(move || {
                let open_res =
                    (|| -> Result<(cpal::Stream, NegotiatedStreamInfo), AudioBackendError> {
                        let device = Self::find_device(&params_owned, EndpointDirection::Output)?;
                        let default_cfg = device
                            .default_output_config()
                            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;
                        let channels = default_cfg.channels().max(1);
                        let sample_rate = default_cfg.sample_rate();
                        let (buffer_size, actual_frames) = Self::select_buffer_size(
                            params_owned.preferred_buffer_frames,
                            sample_rate,
                            default_cfg.buffer_size(),
                        );
                        let sample_format = default_cfg.sample_format();
                        let cfg = StreamConfig {
                            channels,
                            sample_rate,
                            buffer_size,
                        };
                        let err_fn = move |err: cpal::Error| {
                            on_error(err.to_string());
                        };

                        // Zero-allocation, zero-mutex callback moving `on_render` directly (`DR-005`).
                        let stream = match sample_format {
                            SampleFormat::F32 => device
                                .build_output_stream(
                                    cfg,
                                    move |data: &mut [f32], _| on_render(data, channels),
                                    err_fn,
                                    None,
                                )
                                .map_err(|e| {
                                    AudioBackendError::EndpointOpenFailed(e.to_string())
                                })?,
                            SampleFormat::I16 => {
                                let mut conv_buf = [0.0_f32; MAX_CALLBACK_SAMPLES];
                                device
                                    .build_output_stream(
                                        cfg,
                                        move |data: &mut [i16], _| {
                                            for chunk in data.chunks_mut(MAX_CALLBACK_SAMPLES) {
                                                let slice = &mut conv_buf[..chunk.len()];
                                                slice.fill(0.0);
                                                on_render(slice, channels);
                                                for (dst, &v) in chunk.iter_mut().zip(slice.iter())
                                                {
                                                    *dst = (v.clamp(-1.0, 1.0) * 32_767.0) as i16;
                                                }
                                            }
                                        },
                                        err_fn,
                                        None,
                                    )
                                    .map_err(|e| {
                                        AudioBackendError::EndpointOpenFailed(e.to_string())
                                    })?
                            }
                            _ => {
                                return Err(AudioBackendError::EndpointOpenFailed(
                                    "unsupported output sample format".to_string(),
                                ));
                            }
                        };

                        stream
                            .play()
                            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

                        Ok((
                            stream,
                            NegotiatedStreamInfo {
                                sample_rate_hz: sample_rate,
                                channels,
                                buffer_frames: actual_frames,
                            },
                        ))
                    })();

                match open_res {
                    Ok((stream, info)) => {
                        let _ = init_tx.send(Ok(info));
                        let _ = stop_rx.recv();
                        drop(stream);
                    }
                    Err(err) => {
                        let _ = init_tx.send(Err(err));
                    }
                }
            })
            .map_err(|e| AudioBackendError::EndpointOpenFailed(e.to_string()))?;

        let negotiated = init_rx.recv().map_err(|_| {
            AudioBackendError::EndpointOpenFailed("stream thread exited early".into())
        })??;

        Ok(ActiveStreamHandle::new(
            negotiated,
            Box::new(move || {
                let _ = stop_tx.send(());
                let _ = join_handle.join();
            }),
        ))
    }

    fn is_asio_available(&self) -> bool {
        #[cfg(feature = "asio")]
        {
            Self::instantiate_asio_host().is_ok()
        }
        #[cfg(not(feature = "asio"))]
        {
            false
        }
    }
}
