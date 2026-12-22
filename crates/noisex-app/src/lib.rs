#![forbid(unsafe_code)]

pub mod app;
pub mod hotkeys;
pub mod panels;
pub mod single_instance;
pub mod startup;
pub mod strings;
pub mod theme;
pub mod tray;

pub use app::MainCompactWindow;
pub use hotkeys::{HotkeyAction, HotkeyController};
pub use single_instance::{AlreadyRunning, SingleInstanceGuard, Wakeup};
pub use tray::{SystemTrayMenu, TrayAction, TrayVisualState};

pub use noisex_audio::{AudioEndpointInfo, AudioHostKind, EndpointDirection};
pub use noisex_core::{
    AppConfig, DspConfig, EndpointRef, EngineError, EngineErrorCode, EngineTelemetrySnapshot,
    MicMonitorStatus, PipelineEndpointConfig, PipelineId, PipelineMode, PipelineStatus,
    PipelineTelemetry, RoutingValidation, RxChannelMode,
};
pub use noisex_dsp::DenoiserProfile;

/// Returns the canonical crate boundary identifier for workspace DAG verification.
pub const fn crate_boundary_id() -> &'static str {
    "noisex-app"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-app");
        assert_eq!(noisex_core::crate_boundary_id(), "noisex-core");
    }
}
