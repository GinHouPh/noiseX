use serde::{Deserialize, Serialize};

use crate::config::{MicMonitorStatus, PipelineId, PipelineStatus, RoutingValidation};

/// Per-pipeline diagnostics and audio level metrics (`architecture/data_model.md`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineTelemetry {
    pub pipeline_id: PipelineId,
    pub status: PipelineStatus,
    pub input_rms_dbfs: f32,
    pub output_rms_dbfs: f32,
    pub attenuation_db: f32,
    pub vad_speech_prob: f32,
    pub estimated_latency_ms: f32,
    pub dsp_rtf: f32,
    pub drift_ppm: f32,
    pub sample_rate_in_hz: u32,
    pub sample_rate_out_hz: u32,
    pub xrun_count: u64,
}

impl PipelineTelemetry {
    /// Creates default stopped telemetry for `pipeline_id`.
    pub const fn stopped(pipeline_id: PipelineId) -> Self {
        Self {
            pipeline_id,
            status: PipelineStatus::Stopped,
            input_rms_dbfs: -96.0,
            output_rms_dbfs: -96.0,
            attenuation_db: 0.0,
            vad_speech_prob: 0.0,
            estimated_latency_ms: 0.0,
            dsp_rtf: 0.0,
            drift_ppm: 0.0,
            sample_rate_in_hz: 0,
            sample_rate_out_hz: 0,
            xrun_count: 0,
        }
    }
}

/// Complete engine telemetry snapshot read at 10–60 Hz by `noisex-app` (`architecture/data_model.md`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EngineTelemetrySnapshot {
    pub outbound_tx: PipelineTelemetry,
    pub inbound_rx: PipelineTelemetry,
    pub mic_monitor_status: MicMonitorStatus,
    pub mic_monitor_remaining_secs: f32,
    pub routing_validation: RoutingValidation,
    pub active_warning_banner: Option<String>,
}

impl Default for EngineTelemetrySnapshot {
    fn default() -> Self {
        Self {
            outbound_tx: PipelineTelemetry::stopped(PipelineId::OutboundTx),
            inbound_rx: PipelineTelemetry::stopped(PipelineId::InboundRx),
            mic_monitor_status: MicMonitorStatus::Off,
            mic_monitor_remaining_secs: 0.0,
            routing_validation: RoutingValidation::Valid,
            active_warning_banner: None,
        }
    }
}
