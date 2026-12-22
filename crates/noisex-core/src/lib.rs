#![forbid(unsafe_code)]

pub mod config;
pub mod engine;
pub mod error;
pub mod monitor;
pub mod pipeline;
pub mod routing;
pub mod telemetry;

pub use config::{
    load_config, save_config, AppConfig, ConfigPaths, DspConfig, EndpointRef, MicMonitorStatus,
    PipelineEndpointConfig, PipelineId, PipelineMode, PipelineStatus, RoutingValidation,
    RxChannelMode, CURRENT_CONFIG_SCHEMA_VERSION, DEFAULT_HOTKEY_BYPASS, DEFAULT_HOTKEY_TX_MUTE,
    MAX_CONFIG_FILE_BYTES,
};
pub use engine::{EngineController, EngineHandle, MIC_MONITOR_TIMEOUT_SECS};
pub use error::{EngineError, EngineErrorCode};
pub use monitor::MicMonitorController;
pub use pipeline::{AudioPipeline, AudioPipelineHandle};
pub use routing::RoutingValidator;
pub use telemetry::{EngineTelemetrySnapshot, LivePipelineTelemetry, PipelineTelemetry};

/// Returns the canonical crate boundary identifier for workspace DAG verification.
pub const fn crate_boundary_id() -> &'static str {
    "noisex-core"
}

#[cfg(test)]
mod tests {
    use super::*;
    use noisex_audio::MockAudioBackend;

    #[test]
    fn test_core_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-core");
        assert_eq!(noisex_audio::crate_boundary_id(), "noisex-audio");
    }

    #[test]
    fn test_app_config_default_toml_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.toml");

        let mut cfg = AppConfig::default();
        assert_eq!(cfg.schema_version, 1);
        assert_eq!(cfg.pipeline_mode, PipelineMode::OutboundOnly);
        assert_eq!(cfg.rx_channel_mode, RxChannelMode::MonoCentered);
        assert_eq!(cfg.dsp.profile, noisex_dsp::DenoiserProfile::Eco);
        assert!((cfg.dsp.suppression_strength - 0.85).abs() < 1e-6);
        assert_eq!(cfg.outbound_tx.preferred_buffer_frames, Some(192));

        cfg.pipeline_mode = PipelineMode::Bidirectional;
        cfg.dsp.suppression_strength = 0.92;
        save_config(&cfg_path, &cfg).expect("save_config should succeed");

        let (loaded, err) = load_config(&cfg_path);
        assert!(err.is_none());
        assert_eq!(loaded.pipeline_mode, PipelineMode::Bidirectional);
        assert!((loaded.dsp.suppression_strength - 0.92).abs() < 1e-6);
    }

    #[test]
    fn test_engine_controller_list_endpoints_via_mock_backend() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.toml");
        let backend = Box::new(MockAudioBackend::default_desktop_setup());

        let handle = EngineController::spawn(backend, cfg_path);
        let endpoints = handle.list_endpoints();
        assert!(
            endpoints.len() >= 4,
            "expected physical + virtual cable mock endpoints"
        );
        assert!(endpoints.iter().any(|e| e.is_virtual_cable));
    }
}
