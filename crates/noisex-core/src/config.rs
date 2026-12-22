use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use noisex_audio::{AudioEndpointInfo, AudioHostKind, EndpointDirection};
use noisex_dsp::DenoiserProfile;
use serde::{Deserialize, Serialize};

use crate::error::{EngineError, EngineErrorCode};

/// Maximum permitted `config.toml` size in bytes (`64 KB`, `T-003`).
pub const MAX_CONFIG_FILE_BYTES: u64 = 65_536;

/// Current configuration TOML schema version (`contracts/database_schema.md`).
pub const CURRENT_CONFIG_SCHEMA_VERSION: u32 = 1;

/// Identifies one of the two unidirectional voice pipelines (`foundation/glossary.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PipelineId {
    OutboundTx,
    InboundRx,
}

/// Top-level pipeline topology chosen by the user (`foundation/glossary.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PipelineMode {
    #[default]
    OutboundOnly,
    InboundOnly,
    Bidirectional,
}

/// Channel-processing topology for the Inbound Pipeline (`RX`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RxChannelMode {
    #[default]
    MonoCentered,
    DualStereo,
}

/// Standardized `AudioPipeline` lifecycle statuses (`foundation/glossary.md` & `WF-001`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PipelineStatus {
    #[default]
    Stopped,
    Starting,
    Running,
    Bypassed,
    DegradedDeviceLost,
    Error,
}

/// Standardized `MicMonitor` (`"Hear Myself"`) statuses (`WF-002`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MicMonitorStatus {
    #[default]
    Off,
    Active,
}

/// Pre-flight and hot-config routing validation outcomes (`foundation/glossary.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RoutingValidation {
    #[default]
    Valid,
    InvalidMissingDevice,
    InvalidFeedbackLoop,
    InvalidSingleCableBidirectional,
    InvalidMultipleAsioDrivers,
}

/// Persistent reference to a Windows Audio Endpoint (`architecture/data_model.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndpointRef {
    #[serde(default)]
    pub host: AudioHostKind,
    pub device_id: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asio_channel_index: Option<u16>,
}

impl EndpointRef {
    /// Creates an `EndpointRef` from discovered `AudioEndpointInfo`.
    pub fn from_info(info: &AudioEndpointInfo) -> Self {
        Self {
            host: info.host,
            device_id: info.device_id.clone(),
            display_name: info.display_name.clone(),
            asio_channel_index: None,
        }
    }
}

/// Input capture and output render endpoint bindings for one `AudioPipeline`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineEndpointConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_device: Option<EndpointRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_device: Option<EndpointRef>,
    #[serde(default = "default_preferred_buffer_frames")]
    pub preferred_buffer_frames: Option<u32>,
}

const fn default_preferred_buffer_frames() -> Option<u32> {
    Some(192)
}

impl Default for PipelineEndpointConfig {
    fn default() -> Self {
        Self {
            input_device: None,
            output_device: None,
            preferred_buffer_frames: default_preferred_buffer_frames(),
        }
    }
}

/// User-tunable 48 kHz Hybrid DSP Chain parameters (`DR-007`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DspConfig {
    pub profile: DenoiserProfile,
    pub suppression_strength: f32,
    pub hpf_enabled: bool,
    pub hpf_cutoff_hz: f32,
    pub vad_gate_enabled: bool,
    pub vad_gate_threshold_dbfs: f32,
    pub limiter_ceiling_dbfs: f32,
}

impl Default for DspConfig {
    fn default() -> Self {
        Self {
            profile: DenoiserProfile::Eco,
            suppression_strength: 0.85,
            hpf_enabled: true,
            hpf_cutoff_hz: 80.0,
            vad_gate_enabled: true,
            vad_gate_threshold_dbfs: -50.0,
            limiter_ceiling_dbfs: -0.5,
        }
    }
}

/// Default rebindable global hotkey for Bypass Mode (`US-011`, `CR-004`).
pub const DEFAULT_HOTKEY_BYPASS: &str = "Ctrl+Alt+B";
/// Default rebindable global hotkey for TX Mute (`US-011`, `CR-004`).
pub const DEFAULT_HOTKEY_TX_MUTE: &str = "Ctrl+Alt+M";

fn hotkey_is_parseable(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    let parts: Vec<&str> = s.split('+').collect();
    let (modifiers, key) = parts.split_at(parts.len() - 1);
    let key = key[0];
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
        return false;
    }
    // Key must be a single char, digits, or an F-key (F1..=F24).
    let key_ok = key.len() == 1
        || key.chars().all(|c| c.is_ascii_digit())
        || (key.len() >= 2
            && (key.starts_with('F') || key.starts_with('f'))
            && key[1..].chars().all(|c| c.is_ascii_digit())
            && key[1..].parse::<u32>().is_ok_and(|n| (1..=24).contains(&n)));
    if !key_ok {
        return false;
    }
    let mut seen: Vec<String> = Vec::new();
    for m in modifiers {
        let lower = m.trim().to_ascii_lowercase();
        if lower.is_empty()
            || !matches!(
                lower.as_str(),
                "ctrl" | "control" | "alt" | "shift" | "win" | "meta" | "super"
            )
            || seen.contains(&lower)
        {
            return false;
        }
        seen.push(lower);
    }
    true
}

fn sanitize_hotkey(value: &mut String, default: &str) {
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        *value = String::new(); // explicitly unbound
    } else if hotkey_is_parseable(&trimmed) {
        *value = trimmed;
    } else {
        *value = default.to_string();
    }
}

/// Root persisted user configuration (`%APPDATA%\noiseX\config.toml`, `contracts/database_schema.md`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub pipeline_mode: PipelineMode,
    pub auto_start_pipelines: bool,
    pub start_minimized_to_tray: bool,
    /// Opt-in Windows login auto-launch (`--minimized`, `DR-011` / `CR-004`).
    pub launch_at_login: bool,
    /// Rebindable global hotkey for Bypass Mode (`US-011`); empty = unbound.
    pub hotkey_bypass: String,
    /// Rebindable global hotkey for TX Mute (`US-011`, `DR-010`); empty = unbound.
    pub hotkey_tx_mute: String,
    pub outbound_tx: PipelineEndpointConfig,
    pub inbound_rx: PipelineEndpointConfig,
    pub rx_channel_mode: RxChannelMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mic_monitor_output: Option<EndpointRef>,
    pub dsp: DspConfig,
    pub ui_advanced_open: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_CONFIG_SCHEMA_VERSION,
            pipeline_mode: PipelineMode::OutboundOnly,
            auto_start_pipelines: false,
            start_minimized_to_tray: false,
            launch_at_login: false,
            hotkey_bypass: DEFAULT_HOTKEY_BYPASS.to_string(),
            hotkey_tx_mute: DEFAULT_HOTKEY_TX_MUTE.to_string(),
            outbound_tx: PipelineEndpointConfig::default(),
            inbound_rx: PipelineEndpointConfig::default(),
            rx_channel_mode: RxChannelMode::MonoCentered,
            mic_monitor_output: None,
            dsp: DspConfig::default(),
            ui_advanced_open: false,
        }
    }
}

impl AppConfig {
    /// Clamps and sanitizes all fields in-place per `DR-007` and `contracts/database_schema.md`.
    pub fn sanitize_in_place(&mut self) {
        if self.schema_version == 0 {
            self.schema_version = CURRENT_CONFIG_SCHEMA_VERSION;
        }
        sanitize_pipeline_endpoints(&mut self.outbound_tx);
        sanitize_pipeline_endpoints(&mut self.inbound_rx);
        sanitize_optional_endpoint_ref(&mut self.mic_monitor_output);
        sanitize_hotkey(&mut self.hotkey_bypass, DEFAULT_HOTKEY_BYPASS);
        sanitize_hotkey(&mut self.hotkey_tx_mute, DEFAULT_HOTKEY_TX_MUTE);
        if !self.hotkey_bypass.is_empty()
            && self
                .hotkey_bypass
                .eq_ignore_ascii_case(&self.hotkey_tx_mute)
        {
            // Duplicate chord: TX Mute loses (unbound) per database_schema constraint.
            self.hotkey_tx_mute = String::new();
        }

        self.dsp.suppression_strength = clamp_finite(self.dsp.suppression_strength, 0.0, 1.0, 0.85);
        self.dsp.hpf_cutoff_hz = clamp_finite(self.dsp.hpf_cutoff_hz, 60.0, 120.0, 80.0);
        self.dsp.vad_gate_threshold_dbfs =
            clamp_finite(self.dsp.vad_gate_threshold_dbfs, -70.0, -20.0, -50.0);
        self.dsp.limiter_ceiling_dbfs =
            clamp_finite(self.dsp.limiter_ceiling_dbfs, -6.0, -0.1, -0.5);
    }

    /// Seeds sensible first-run endpoint defaults from discovered `endpoints` (`WF-004`).
    pub fn seed_first_run_endpoints(&mut self, endpoints: &[AudioEndpointInfo]) {
        if self.outbound_tx.input_device.is_none() {
            self.outbound_tx.input_device = endpoints
                .iter()
                .find(|e| {
                    e.direction == EndpointDirection::Input
                        && e.is_default_os_device
                        && !e.is_virtual_cable
                })
                .or_else(|| {
                    endpoints
                        .iter()
                        .find(|e| e.direction == EndpointDirection::Input && !e.is_virtual_cable)
                })
                .map(EndpointRef::from_info);
        }

        if self.outbound_tx.output_device.is_none() {
            self.outbound_tx.output_device = endpoints
                .iter()
                .find(|e| e.direction == EndpointDirection::Output && e.is_virtual_cable)
                .map(EndpointRef::from_info);
        }

        let default_headphones = endpoints
            .iter()
            .find(|e| {
                e.direction == EndpointDirection::Output
                    && e.is_default_os_device
                    && !e.is_virtual_cable
            })
            .or_else(|| {
                endpoints
                    .iter()
                    .find(|e| e.direction == EndpointDirection::Output && !e.is_virtual_cable)
            })
            .map(EndpointRef::from_info);

        if self.inbound_rx.output_device.is_none() {
            self.inbound_rx.output_device = default_headphones.clone();
        }
        if self.mic_monitor_output.is_none() {
            self.mic_monitor_output = default_headphones;
        }
    }
}

fn clamp_finite(value: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if !value.is_finite() {
        tracing::warn!("Non-finite DSP config parameter encountered; resetting to {fallback}");
        fallback
    } else if value < min || value > max {
        tracing::warn!("Out-of-bounds DSP config parameter {value}; clamping to [{min}, {max}]");
        value.clamp(min, max)
    } else {
        value
    }
}

fn sanitize_pipeline_endpoints(cfg: &mut PipelineEndpointConfig) {
    if let Some(frames) = cfg.preferred_buffer_frames {
        cfg.preferred_buffer_frames = Some(frames.clamp(64, 2048));
    }
    sanitize_optional_endpoint_ref(&mut cfg.input_device);
    sanitize_optional_endpoint_ref(&mut cfg.output_device);
}

fn sanitize_optional_endpoint_ref(slot: &mut Option<EndpointRef>) {
    let should_clear = if let Some(ep) = slot.as_mut() {
        if ep.device_id.trim().is_empty() || ep.device_id.len() > 512 {
            tracing::warn!("Invalid EndpointRef.device_id length; clearing endpoint binding");
            true
        } else {
            if ep.display_name.len() > 256 {
                let mut end = 256;
                while end > 0 && !ep.display_name.is_char_boundary(end) {
                    end -= 1;
                }
                ep.display_name.truncate(end);
            }
            false
        }
    } else {
        false
    };

    if should_clear {
        *slot = None;
    }
}

/// Resolves standard `%APPDATA%\noiseX\config.toml` and `%LOCALAPPDATA%\noiseX\logs` paths
/// honoring optional `NOISEX_CONFIG_PATH` and `NOISEX_LOG_DIR` overrides (`infrastructure.md`).
pub struct ConfigPaths;

impl ConfigPaths {
    /// Returns the resolved `config.toml` path.
    pub fn resolve_config_path() -> PathBuf {
        if let Ok(override_path) = std::env::var("NOISEX_CONFIG_PATH") {
            let trimmed = override_path.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("noiseX")
            .join("config.toml")
    }

    /// Returns the resolved rolling log directory path.
    pub fn resolve_log_dir() -> PathBuf {
        if let Ok(override_dir) = std::env::var("NOISEX_LOG_DIR") {
            let trimmed = override_dir.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("noiseX")
            .join("logs")
    }
}

/// Loads and sanitizes `AppConfig` from `path` (`WF-004`, `NFR-009`).
/// If the file is corrupted or exceeds `64 KB`, backs it up to `config.toml.bak` and returns defaults + `ErrConfigCorrupt`.
pub fn load_config(path: &Path) -> (AppConfig, Option<EngineError>) {
    if !path.exists() {
        return (AppConfig::default(), None);
    }

    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(err) => {
            return (
                AppConfig::default(),
                Some(EngineError::new(
                    EngineErrorCode::ErrConfigCorrupt,
                    format!("Could not read config metadata ({err}); defaults restored."),
                )),
            );
        }
    };

    if meta.len() > MAX_CONFIG_FILE_BYTES {
        backup_corrupt_config(path);
        return (
            AppConfig::default(),
            Some(EngineError::new(
                EngineErrorCode::ErrConfigCorrupt,
                "Saved settings exceeded 64 KB limit and were backed up to config.toml.bak; defaults restored.",
            )),
        );
    }

    let mut raw = String::new();
    let read_res = File::open(path).and_then(|mut f| f.read_to_string(&mut raw));
    if read_res.is_err() {
        backup_corrupt_config(path);
        return (
            AppConfig::default(),
            Some(EngineError::new(
                EngineErrorCode::ErrConfigCorrupt,
                "Saved settings were unreadable UTF-8 and backed up to config.toml.bak; defaults restored.",
            )),
        );
    }

    match toml::from_str::<AppConfig>(&raw) {
        Ok(mut parsed) => {
            parsed.sanitize_in_place();
            (parsed, None)
        }
        Err(_) => {
            backup_corrupt_config(path);
            (
                AppConfig::default(),
                Some(EngineError::new(
                    EngineErrorCode::ErrConfigCorrupt,
                    "Saved settings were corrupted and backed up to config.toml.bak; defaults restored.",
                )),
            )
        }
    }
}

fn backup_corrupt_config(path: &Path) {
    let bak_path = path.with_extension("toml.bak");
    let _ = fs::copy(path, bak_path);
}

/// Atomically writes `config` to `path` via write-temp + `sync_all` + `rename` (`NFR-009`).
pub fn save_config(path: &Path, config: &AppConfig) -> Result<(), EngineError> {
    let mut sanitized = config.clone();
    sanitized.sanitize_in_place();

    let serialized = toml::to_string_pretty(&sanitized).map_err(|err| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!("Failed to serialize configuration: {err}"),
        )
    })?;

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|err| {
                EngineError::new(
                    EngineErrorCode::ErrCliIo,
                    format!("Failed to create config directory: {err}"),
                )
            })?;
        }
    }

    let tmp_path = path.with_extension("toml.tmp");
    {
        let mut tmp_file = File::create(&tmp_path).map_err(|err| {
            EngineError::new(
                EngineErrorCode::ErrCliIo,
                format!("Failed to create temporary config file: {err}"),
            )
        })?;
        tmp_file.write_all(serialized.as_bytes()).map_err(|err| {
            EngineError::new(
                EngineErrorCode::ErrCliIo,
                format!("Failed to write temporary config file: {err}"),
            )
        })?;
        tmp_file.sync_all().map_err(|err| {
            EngineError::new(
                EngineErrorCode::ErrCliIo,
                format!("Failed to flush temporary config file: {err}"),
            )
        })?;
    }

    fs::rename(&tmp_path, path).map_err(|err| {
        EngineError::new(
            EngineErrorCode::ErrCliIo,
            format!("Failed to atomically replace config.toml: {err}"),
        )
    })
}
