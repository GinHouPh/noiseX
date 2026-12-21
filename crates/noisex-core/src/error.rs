use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Standardized error code catalog matching `contracts/api_contracts.md` and `domain/workflows.md` 1-to-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EngineErrorCode {
    ErrMissingDevice,
    ErrSingleCableBidirectional,
    ErrFeedbackLoop,
    ErrMultipleAsioDrivers,
    ErrAsioUnavailable,
    ErrEndpointOpenFailed,
    ErrDeviceLost,
    ErrMonitorOpenFailed,
    ErrMonitorRequiresVisibleUi,
    ErrPipelineNotRunning,
    ErrConfigCorrupt,
    ErrCliIo,
    ErrInvalidWav,
}

impl EngineErrorCode {
    /// Returns the canonical wire string representation (`ERR_*`).
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::ErrMissingDevice => "ERR_MISSING_DEVICE",
            Self::ErrSingleCableBidirectional => "ERR_SINGLE_CABLE_BIDIRECTIONAL",
            Self::ErrFeedbackLoop => "ERR_FEEDBACK_LOOP",
            Self::ErrMultipleAsioDrivers => "ERR_MULTIPLE_ASIO_DRIVERS",
            Self::ErrAsioUnavailable => "ERR_ASIO_UNAVAILABLE",
            Self::ErrEndpointOpenFailed => "ERR_ENDPOINT_OPEN_FAILED",
            Self::ErrDeviceLost => "ERR_DEVICE_LOST",
            Self::ErrMonitorOpenFailed => "ERR_MONITOR_OPEN_FAILED",
            Self::ErrMonitorRequiresVisibleUi => "ERR_MONITOR_REQUIRES_VISIBLE_UI",
            Self::ErrPipelineNotRunning => "ERR_PIPELINE_NOT_RUNNING",
            Self::ErrConfigCorrupt => "ERR_CONFIG_CORRUPT",
            Self::ErrCliIo => "ERR_CLI_IO",
            Self::ErrInvalidWav => "ERR_INVALID_WAV",
        }
    }
}

/// Typed result error envelope across `noisex-core` (`contracts/api_contracts.md`).
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[error("[{}] {message}", code.as_wire_str())]
pub struct EngineError {
    pub code: EngineErrorCode,
    pub message: String,
}

impl EngineError {
    /// Constructs a new `EngineError` with `code` and user-facing `message`.
    pub fn new(code: EngineErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
