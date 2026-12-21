use std::sync::{Arc, Mutex};

use crate::backend::{
    detect_virtual_cable_group, AudioBackend, AudioBackendError, AudioEndpointInfo, AudioHostKind,
    EndpointDirection,
};

/// Deterministic in-memory audio backend used across headless unit, hot-plug, and CI tests.
#[derive(Debug, Clone)]
pub struct MockAudioBackend {
    endpoints: Arc<Mutex<Vec<AudioEndpointInfo>>>,
    asio_available: bool,
}

impl MockAudioBackend {
    /// Creates a `MockAudioBackend` with a custom list of endpoints.
    pub fn with_endpoints(endpoints: Vec<AudioEndpointInfo>, asio_available: bool) -> Self {
        Self {
            endpoints: Arc::new(Mutex::new(endpoints)),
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

    /// Replaces the current mock endpoint list (simulating USB hot-plug / unplug).
    pub fn set_endpoints(&self, endpoints: Vec<AudioEndpointInfo>) {
        if let Ok(mut guard) = self.endpoints.lock() {
            *guard = endpoints;
        }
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

    fn is_asio_available(&self) -> bool {
        self.asio_available
    }
}
