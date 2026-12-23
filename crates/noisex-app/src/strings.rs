use noisex_core::EngineErrorCode;

/// Centralized `en-US` UI labels (`contracts/design_system.md` — no scattered hardcoded literals).
pub const APP_TITLE: &str = "noiseX — Voice Call Noise Cancellation";
pub const LABEL_START_ENGINE: &str = "Start Engine";
pub const LABEL_STOP_ENGINE: &str = "Stop Engine";
pub const LABEL_BYPASS_ON: &str = "Bypass: On";
pub const LABEL_BYPASS_OFF: &str = "Bypass: Off";
pub const LABEL_REFRESH_DEVICES: &str = "Refresh Devices";
pub const LABEL_TEST_MIC: &str = "Test Mic";
pub const LABEL_OUTBOUND_MIC: &str = "Outbound (Mic)";
pub const LABEL_INBOUND_CALLERS: &str = "Inbound (Callers)";
pub const LABEL_BIDIRECTIONAL_BOTH: &str = "Bidirectional (Both)";
pub const LABEL_TX_INPUT: &str = "TX Input (Mic)";
pub const LABEL_TX_OUTPUT: &str = "TX Output (Virtual Cable)";
pub const LABEL_RX_INPUT: &str = "RX Input (Virtual Cable)";
pub const LABEL_RX_OUTPUT: &str = "RX Output (Headphones)";
pub const LABEL_ECO: &str = "Eco (Low CPU · 10ms)";
pub const LABEL_MAX: &str = "Max (Deep Isolation · 20ms)";
pub const TOOLTIP_ECO: &str = "RNNoise pure-Rust engine (<2% CPU, great for fans & steady noise)";
pub const TOOLTIP_MAX: &str =
    "Zero-Alloc Hybrid DeepFilter engine (blocks mechanical keyboards, clatter & dogs)";
pub const LABEL_STRENGTH: &str = "Suppression Strength";
/// Selected-card text marker (`CR-006`: selection is text, never color alone).
pub const LABEL_CARD_ON: &str = "ON";
/// Unselected toggle text marker (`CR-008`: switch state is text, never position/color alone).
pub const LABEL_CARD_OFF: &str = "OFF";
pub const LABEL_INPUT_LEVEL: &str = "Input Level (dBFS)";
pub const LABEL_OUTPUT_LEVEL: &str = "Clean Output Level (dBFS)";
pub const LABEL_NOISE_REMOVED: &str = "Noise Removed (dB)";
pub const LABEL_ADVANCED: &str = "Advanced";
pub const NO_VIRTUAL_CABLE_HINT: &str =
    "No Virtual Audio Cable detected — install VB-Cable to route clean audio into Zoom/Teams/Discord. You can still test noise suppression right now using Test Mic.";

/// Maps every `EngineErrorCode` to its actionable user-facing message (`domain/workflows.md` catalog).
#[must_use]
pub fn error_message(code: EngineErrorCode) -> &'static str {
    match code {
        EngineErrorCode::ErrMissingDevice => {
            "Select both an input and output audio device for the active pipeline."
        }
        EngineErrorCode::ErrSingleCableBidirectional => {
            "Bidirectional mode requires two separate virtual cables — select a second cable such as VB-Cable B for Inbound input."
        }
        EngineErrorCode::ErrFeedbackLoop => {
            "Selected devices form an audio feedback loop and were blocked — choose non-looping input and output devices."
        }
        EngineErrorCode::ErrMultipleAsioDrivers => {
            "Windows ASIO allows only one ASIO driver at a time — pair your ASIO device with a WASAPI virtual cable, or select channels on the same ASIO interface."
        }
        EngineErrorCode::ErrAsioUnavailable => {
            "ASIO backend is unavailable (no ASIO drivers detected or binary built without ASIO support) — WASAPI remains available."
        }
        EngineErrorCode::ErrEndpointOpenFailed => {
            "Could not open the audio device (it may be locked in exclusive mode by another application) — close that app or pick another device."
        }
        EngineErrorCode::ErrDeviceLost => {
            "Audio device disconnected — waiting to auto-reconnect when plugged back in."
        }
        EngineErrorCode::ErrMonitorOpenFailed => {
            "Could not start Mic Test on the selected playback device."
        }
        EngineErrorCode::ErrMonitorRequiresVisibleUi => {
            "Open the noiseX window to run Mic Test."
        }
        EngineErrorCode::ErrPipelineNotRunning => {
            "Start the engine before toggling Bypass Mode."
        }
        EngineErrorCode::ErrConfigCorrupt => {
            "Saved settings were corrupted and backed up to config.toml.bak; defaults restored."
        }
        EngineErrorCode::ErrCliIo => {
            "File I/O error — check that the input path exists and the output directory is writable."
        }
        EngineErrorCode::ErrInvalidWav => {
            "Unsupported or corrupted WAV file (expected PCM or 32-bit float WAV)."
        }
    }
}
