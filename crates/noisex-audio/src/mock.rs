use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::backend::{
    detect_virtual_cable_group, ActiveStreamHandle, AudioBackend, AudioBackendError,
    AudioEndpointInfo, AudioHostKind, EndpointDirection, InputSamplesCallback,
    NegotiatedStreamInfo, OutputRenderCallback, StreamErrorCallback, StreamOpenParams,
};

struct MockInputEntry {
    device_id: String,
    channels: u16,
    on_samples: InputSamplesCallback,
    on_error: StreamErrorCallback,
}

struct MockOutputEntry {
    device_id: String,
    channels: u16,
    on_render: OutputRenderCallback,
    on_error: StreamErrorCallback,
}

#[derive(Default)]
struct MockStreamsRegistry {
    inputs: HashMap<u64, MockInputEntry>,
    outputs: HashMap<u64, MockOutputEntry>,
}

/// Deterministic in-memory audio backend used across headless unit, hot-plug, and CI tests.
#[derive(Clone)]
pub struct MockAudioBackend {
    endpoints: Arc<Mutex<Vec<AudioEndpointInfo>>>,
    removed_endpoints: Arc<Mutex<Vec<AudioEndpointInfo>>>,
    streams: Arc<Mutex<MockStreamsRegistry>>,
    next_stream_id: Arc<AtomicU64>,
    asio_available: bool,
}

impl std::fmt::Debug for MockAudioBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockAudioBackend")
            .field("asio_available", &self.asio_available)
            .finish()
    }
}

impl MockAudioBackend {
    /// Creates a `MockAudioBackend` with a custom list of endpoints.
    pub fn with_endpoints(endpoints: Vec<AudioEndpointInfo>, asio_available: bool) -> Self {
        Self {
            endpoints: Arc::new(Mutex::new(endpoints)),
            removed_endpoints: Arc::new(Mutex::new(Vec::new())),
            streams: Arc::new(Mutex::new(MockStreamsRegistry::default())),
            next_stream_id: Arc::new(AtomicU64::new(1)),
            asio_available,
        }
    }

    /// Standard Windows desktop call setup: USB Mic, Headphones, and single VB-Cable (`CABLE Input`/`Output`).
    pub fn default_desktop_setup() -> Self {
        let endpoints = vec![
            Self::make_endpoint(
                "wasapi-mic-default",
                "Microphone (USB Condenser Mic)",
                AudioHostKind::Wasapi,
                EndpointDirection::Input,
                48_000,
                1,
                true,
            ),
            Self::make_endpoint(
                "wasapi-cable-a-render",
                "CABLE Input (VB-Audio Virtual Cable)",
                AudioHostKind::Wasapi,
                EndpointDirection::Output,
                48_000,
                2,
                false,
            ),
            Self::make_endpoint(
                "wasapi-cable-a-capture",
                "CABLE Output (VB-Audio Virtual Cable)",
                AudioHostKind::Wasapi,
                EndpointDirection::Input,
                48_000,
                2,
                false,
            ),
            Self::make_endpoint(
                "wasapi-headphones-default",
                "Headphones (Realtek High Definition Audio)",
                AudioHostKind::Wasapi,
                EndpointDirection::Output,
                48_000,
                2,
                true,
            ),
        ];
        Self::with_endpoints(endpoints, false)
    }

    /// Dual-cable desktop setup (`VB-Cable A` + `VB-Cable B`) for `Bidirectional` pipeline tests.
    pub fn dual_cable_setup() -> Self {
        let endpoints = vec![
            Self::make_endpoint(
                "wasapi-mic-default",
                "Microphone (USB Condenser Mic)",
                AudioHostKind::Wasapi,
                EndpointDirection::Input,
                48_000,
                1,
                true,
            ),
            Self::make_endpoint(
                "wasapi-cable-a-render",
                "CABLE-A Input (VB-Audio Cable A)",
                AudioHostKind::Wasapi,
                EndpointDirection::Output,
                48_000,
                2,
                false,
            ),
            Self::make_endpoint(
                "wasapi-cable-a-capture",
                "CABLE-A Output (VB-Audio Cable A)",
                AudioHostKind::Wasapi,
                EndpointDirection::Input,
                48_000,
                2,
                false,
            ),
            Self::make_endpoint(
                "wasapi-cable-b-render",
                "CABLE-B Input (VB-Audio Cable B)",
                AudioHostKind::Wasapi,
                EndpointDirection::Output,
                48_000,
                2,
                false,
            ),
            Self::make_endpoint(
                "wasapi-cable-b-capture",
                "CABLE-B Output (VB-Audio Cable B)",
                AudioHostKind::Wasapi,
                EndpointDirection::Input,
                48_000,
                2,
                false,
            ),
            Self::make_endpoint(
                "wasapi-headphones-default",
                "Headphones (Realtek High Definition Audio)",
                AudioHostKind::Wasapi,
                EndpointDirection::Output,
                48_000,
                2,
                true,
            ),
        ];
        Self::with_endpoints(endpoints, false)
    }

    /// Hybrid ASIO XLR interface + dual WASAPI Virtual Audio Cable setup (`FLOW-003`).
    pub fn asio_hybrid_setup() -> Self {
        let mut endpoints = Self::dual_cable_setup()
            .list_endpoints(None)
            .unwrap_or_default();
        endpoints.push(Self::make_endpoint(
            "asio-focusrite-usb",
            "Focusrite USB ASIO",
            AudioHostKind::Asio,
            EndpointDirection::Input,
            48_000,
            2,
            false,
        ));
        endpoints.push(Self::make_endpoint(
            "asio-other-driver",
            "ASIO4ALL v2",
            AudioHostKind::Asio,
            EndpointDirection::Output,
            48_000,
            2,
            false,
        ));
        Self::with_endpoints(endpoints, true)
    }

    /// Helper building an `AudioEndpointInfo` enriched with `detect_virtual_cable_group`.
    pub fn make_endpoint(
        device_id: &str,
        display_name: &str,
        host: AudioHostKind,
        direction: EndpointDirection,
        default_sample_rate_hz: u32,
        max_channels: u16,
        is_default_os_device: bool,
    ) -> AudioEndpointInfo {
        let group = detect_virtual_cable_group(display_name);
        AudioEndpointInfo {
            device_id: device_id.to_string(),
            display_name: display_name.to_string(),
            host,
            direction,
            default_sample_rate_hz,
            max_channels,
            is_default_os_device,
            is_virtual_cable: group.is_some(),
            virtual_cable_group_key: group,
        }
    }

    /// Replaces the current mock endpoint list.
    pub fn set_endpoints(&self, endpoints: Vec<AudioEndpointInfo>) {
        if let Ok(mut guard) = self.endpoints.lock() {
            *guard = endpoints;
        }
    }

    /// Pumps synthetic interleaved input samples into any open mock input stream on `device_id`.
    pub fn pump_synthetic_input(&self, device_id: &str, interleaved_samples: &[f32]) {
        if let Ok(mut reg) = self.streams.lock() {
            for entry in reg.inputs.values_mut() {
                if entry.device_id == device_id {
                    let ch = entry.channels;
                    (entry.on_samples)(interleaved_samples, ch);
                }
            }
        }
    }

    /// Pulls rendered interleaved output samples from any open mock output stream on `device_id`.
    pub fn pull_synthetic_output(&self, device_id: &str, out_interleaved: &mut [f32]) {
        if let Ok(mut reg) = self.streams.lock() {
            for entry in reg.outputs.values_mut() {
                if entry.device_id == device_id {
                    let ch = entry.channels;
                    (entry.on_render)(out_interleaved, ch);
                }
            }
        }
    }

    /// Simulates mid-call USB hot-unplug (`AUDCLNT_E_DEVICE_INVALIDATED`): removes `device_id` from
    /// active endpoints and fires `on_error` on any open stream bound to `device_id` (`US-007`).
    pub fn trigger_device_disconnect(&self, device_id: &str) {
        if let Ok(mut eps) = self.endpoints.lock() {
            let mut stashed = Vec::new();
            eps.retain(|ep| {
                if ep.device_id == device_id {
                    stashed.push(ep.clone());
                    false
                } else {
                    true
                }
            });
            if let Ok(mut removed) = self.removed_endpoints.lock() {
                removed.extend(stashed);
            }
        }

        if let Ok(mut reg) = self.streams.lock() {
            for entry in reg.inputs.values_mut() {
                if entry.device_id == device_id {
                    (entry.on_error)("AUDCLNT_E_DEVICE_INVALIDATED: mock device unplugged".into());
                }
            }
            for entry in reg.outputs.values_mut() {
                if entry.device_id == device_id {
                    (entry.on_error)("AUDCLNT_E_DEVICE_INVALIDATED: mock device unplugged".into());
                }
            }
        }
    }

    /// Re-attaches a previously disconnected mock `device_id` (`US-007` hot-plug recovery).
    pub fn reconnect_device(&self, device_id: &str) {
        let mut restored = Vec::new();
        if let Ok(mut removed) = self.removed_endpoints.lock() {
            removed.retain(|ep| {
                if ep.device_id == device_id {
                    restored.push(ep.clone());
                    false
                } else {
                    true
                }
            });
        }
        if !restored.is_empty() {
            if let Ok(mut eps) = self.endpoints.lock() {
                eps.extend(restored);
            }
        }
    }

    fn lookup_endpoint(
        &self,
        params: &StreamOpenParams,
        direction: EndpointDirection,
    ) -> Result<AudioEndpointInfo, AudioBackendError> {
        if params.host == AudioHostKind::Asio && !self.asio_available {
            return Err(AudioBackendError::AsioUnavailable);
        }
        let guard = self
            .endpoints
            .lock()
            .map_err(|_| AudioBackendError::EndpointOpenFailed("mock lock poisoned".into()))?;
        guard
            .iter()
            .find(|ep| {
                ep.direction == direction
                    && ep.host == params.host
                    && (ep.device_id == params.device_id || ep.display_name == params.display_name)
            })
            .cloned()
            .ok_or_else(|| AudioBackendError::DeviceNotFound(params.device_id.clone()))
    }
}

impl AudioBackend for MockAudioBackend {
    fn list_endpoints(
        &self,
        host_filter: Option<AudioHostKind>,
    ) -> Result<Vec<AudioEndpointInfo>, AudioBackendError> {
        if host_filter == Some(AudioHostKind::Asio) && !self.asio_available {
            return Err(AudioBackendError::AsioUnavailable);
        }
        let guard = self
            .endpoints
            .lock()
            .map_err(|_| AudioBackendError::EndpointOpenFailed("mock lock poisoned".into()))?;
        let filtered = guard
            .iter()
            .filter(|ep| host_filter.is_none_or(|h| ep.host == h))
            .cloned()
            .collect();
        Ok(filtered)
    }

    fn open_input_stream(
        &self,
        params: &StreamOpenParams,
        on_samples: InputSamplesCallback,
        on_error: StreamErrorCallback,
    ) -> Result<ActiveStreamHandle, AudioBackendError> {
        let ep = self.lookup_endpoint(params, EndpointDirection::Input)?;
        let id = self.next_stream_id.fetch_add(1, Ordering::Relaxed);
        let negotiated = NegotiatedStreamInfo {
            sample_rate_hz: ep.default_sample_rate_hz,
            channels: ep.max_channels.max(1),
            buffer_frames: params.preferred_buffer_frames.clamp(64, 2048),
        };

        if let Ok(mut reg) = self.streams.lock() {
            reg.inputs.insert(
                id,
                MockInputEntry {
                    device_id: ep.device_id,
                    channels: negotiated.channels,
                    on_samples,
                    on_error,
                },
            );
        }

        let reg_ref = Arc::clone(&self.streams);
        Ok(ActiveStreamHandle::new(
            negotiated,
            Box::new(move || {
                if let Ok(mut reg) = reg_ref.lock() {
                    reg.inputs.remove(&id);
                }
            }),
        ))
    }

    fn open_output_stream(
        &self,
        params: &StreamOpenParams,
        on_render: OutputRenderCallback,
        on_error: StreamErrorCallback,
    ) -> Result<ActiveStreamHandle, AudioBackendError> {
        let ep = self.lookup_endpoint(params, EndpointDirection::Output)?;
        let id = self.next_stream_id.fetch_add(1, Ordering::Relaxed);
        let negotiated = NegotiatedStreamInfo {
            sample_rate_hz: ep.default_sample_rate_hz,
            channels: ep.max_channels.max(1),
            buffer_frames: params.preferred_buffer_frames.clamp(64, 2048),
        };

        if let Ok(mut reg) = self.streams.lock() {
            reg.outputs.insert(
                id,
                MockOutputEntry {
                    device_id: ep.device_id,
                    channels: negotiated.channels,
                    on_render,
                    on_error,
                },
            );
        }

        let reg_ref = Arc::clone(&self.streams);
        Ok(ActiveStreamHandle::new(
            negotiated,
            Box::new(move || {
                if let Ok(mut reg) = reg_ref.lock() {
                    reg.outputs.remove(&id);
                }
            }),
        ))
    }

    fn is_asio_available(&self) -> bool {
        self.asio_available
    }
}
