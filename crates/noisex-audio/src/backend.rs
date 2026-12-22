use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Windows audio driver host backend (`ADR-004`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AudioHostKind {
    /// Windows Audio Session API Shared Low-Latency (default).
    #[default]
    Wasapi,
    /// Optional Steinberg ASIO backend (`--features asio`).
    Asio,
}

/// Capture (`Input`) or Render (`Output`) endpoint direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndpointDirection {
    Input,
    Output,
}

/// Discovered metadata for a Windows capture or render Audio Endpoint (`architecture/data_model.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioEndpointInfo {
    pub device_id: String,
    pub display_name: String,
    pub host: AudioHostKind,
    pub direction: EndpointDirection,
    pub default_sample_rate_hz: u32,
    pub max_channels: u16,
    pub is_default_os_device: bool,
    pub is_virtual_cable: bool,
    pub virtual_cable_group_key: Option<String>,
}

/// Parameters requesting an input or output real-time audio stream (`ADR-004`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamOpenParams {
    pub host: AudioHostKind,
    pub device_id: String,
    pub display_name: String,
    pub preferred_buffer_frames: u32,
    pub asio_channel_index: Option<u16>,
}

/// Actual negotiated stream parameters reported by the OS audio host (`CR-005`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegotiatedStreamInfo {
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub buffer_frames: u32,
}

/// Thread-safe (`Send`) RAII handle keeping an active capture or render stream open until dropped.
pub struct ActiveStreamHandle {
    negotiated: NegotiatedStreamInfo,
    on_stop: Option<Box<dyn FnOnce() + Send>>,
}

impl ActiveStreamHandle {
    /// Wraps negotiated stream parameters and an optional stop/join closure invoked on `Drop`.
    pub fn new(negotiated: NegotiatedStreamInfo, on_stop: Box<dyn FnOnce() + Send>) -> Self {
        Self {
            negotiated,
            on_stop: Some(on_stop),
        }
    }

    /// Returns negotiated sample rate, channel count, and buffer period frames.
    pub const fn negotiated(&self) -> NegotiatedStreamInfo {
        self.negotiated
    }
}

impl Drop for ActiveStreamHandle {
    fn drop(&mut self) {
        if let Some(stop_fn) = self.on_stop.take() {
            stop_fn();
        }
    }
}

/// Real-time input capture callback `(interleaved_f32_samples, channels)`.
pub type InputSamplesCallback = Box<dyn FnMut(&[f32], u16) + Send + 'static>;

/// Real-time output render callback `(interleaved_f32_out_buffer, channels)`.
pub type OutputRenderCallback = Box<dyn FnMut(&mut [f32], u16) + Send + 'static>;

/// Non-blocking stream error callback `(driver_error_description)`.
pub type StreamErrorCallback = Box<dyn FnMut(String) + Send + 'static>;

/// Low-level audio backend errors mapped into `noisex_core::EngineError` (`contracts/api_contracts.md`).
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AudioBackendError {
    #[error(
        "ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support)"
    )]
    AsioUnavailable,
    #[error("Requested audio device was not found: {0}")]
    DeviceNotFound(String),
    #[error("Could not open audio device: {0}")]
    EndpointOpenFailed(String),
}

/// Heuristic detector normalizing known Virtual Audio Cable display names into a shared cable pair key
/// (`US-005`, `DR-001`, `DR-002`).
pub fn detect_virtual_cable_group(display_name: &str) -> Option<String> {
    let lower = display_name.to_ascii_lowercase();

    if lower.contains("cable-a") || lower.contains("vb-audio cable a") {
        return Some("vb-cable-a".to_string());
    }
    if lower.contains("cable-b") || lower.contains("vb-audio cable b") {
        return Some("vb-cable-b".to_string());
    }
    if lower.contains("cable-c") || lower.contains("vb-audio cable c") {
        return Some("vb-cable-c".to_string());
    }
    if lower.contains("cable-d") || lower.contains("vb-audio cable d") {
        return Some("vb-cable-d".to_string());
    }
    if lower.contains("vb-audio virtual cable")
        || lower.starts_with("cable input")
        || lower.starts_with("cable output")
    {
        return Some("vb-cable-default".to_string());
    }
    if lower.contains("virtual audio cable") {
        for idx in 1..=8 {
            let needle = format!("line {idx}");
            if lower.contains(&needle) {
                return Some(format!("vac-line-{idx}"));
            }
        }
        return Some("vac-default".to_string());
    }
    if lower.contains("voicemeeter") {
        if lower.contains("aux") {
            return Some("voicemeeter-aux".to_string());
        }
        if lower.contains("vaio3") {
            return Some("voicemeeter-vaio3".to_string());
        }
        return Some("voicemeeter-vaio".to_string());
    }

    None
}

/// Abstraction over Windows WASAPI/ASIO (`cpal`) and deterministic `MockAudioBackend` (`ADR-004`).
pub trait AudioBackend: Send + Sync {
    /// Lists capture and render endpoints for `host_filter` (`None` returns all available hosts).
    fn list_endpoints(
        &self,
        host_filter: Option<AudioHostKind>,
    ) -> Result<Vec<AudioEndpointInfo>, AudioBackendError>;

    /// Opens and starts a real-time capture stream on the requested input Audio Endpoint.
    fn open_input_stream(
        &self,
        params: &StreamOpenParams,
        on_samples: InputSamplesCallback,
        on_error: StreamErrorCallback,
    ) -> Result<ActiveStreamHandle, AudioBackendError>;

    /// Opens and starts a real-time render stream on the requested output Audio Endpoint.
    fn open_output_stream(
        &self,
        params: &StreamOpenParams,
        on_render: OutputRenderCallback,
        on_error: StreamErrorCallback,
    ) -> Result<ActiveStreamHandle, AudioBackendError>;

    /// Returns whether the binary was compiled with ASIO support and at least one ASIO driver exists.
    fn is_asio_available(&self) -> bool {
        cfg!(feature = "asio")
    }
}
