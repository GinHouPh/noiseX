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

/// Low-level audio backend errors mapped into `noisex_core::EngineError` (`contracts/api_contracts.md`).
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AudioBackendError {
    #[error("ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support)")]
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

    /// Returns whether the binary was compiled with ASIO support and at least one ASIO driver exists.
    fn is_asio_available(&self) -> bool {
        cfg!(feature = "asio")
    }
}
