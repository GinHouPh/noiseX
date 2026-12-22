use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use noisex_dsp::AtomicF32;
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

/// Wait-free live telemetry cell updated by MMCSS DSP workers (`DR-005`) and read by the GUI.
#[derive(Debug)]
pub struct LivePipelineTelemetry {
    status_code: AtomicU32,
    pub input_rms_dbfs: AtomicF32,
    pub output_rms_dbfs: AtomicF32,
    pub attenuation_db: AtomicF32,
    pub vad_speech_prob: AtomicF32,
    pub estimated_latency_ms: AtomicF32,
    pub dsp_rtf: AtomicF32,
    pub drift_ppm: AtomicF32,
    pub sample_rate_in_hz: AtomicU32,
    pub sample_rate_out_hz: AtomicU32,
    pub xrun_count: AtomicU64,
}

const fn encode_status(status: PipelineStatus) -> u32 {
    match status {
        PipelineStatus::Stopped => 0,
        PipelineStatus::Starting => 1,
        PipelineStatus::Running => 2,
        PipelineStatus::Bypassed => 3,
        PipelineStatus::DegradedDeviceLost => 4,
        PipelineStatus::Error => 5,
    }
}

const fn decode_status(code: u32) -> PipelineStatus {
    match code {
        1 => PipelineStatus::Starting,
        2 => PipelineStatus::Running,
        3 => PipelineStatus::Bypassed,
        4 => PipelineStatus::DegradedDeviceLost,
        5 => PipelineStatus::Error,
        _ => PipelineStatus::Stopped,
    }
}

impl Default for LivePipelineTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

impl LivePipelineTelemetry {
    /// Creates a live telemetry cell in `Stopped` state at `-96.0 dBFS` silence floor.
    pub fn new() -> Self {
        Self {
            status_code: AtomicU32::new(encode_status(PipelineStatus::Stopped)),
            input_rms_dbfs: AtomicF32::new(-96.0),
            output_rms_dbfs: AtomicF32::new(-96.0),
            attenuation_db: AtomicF32::new(0.0),
            vad_speech_prob: AtomicF32::new(0.0),
            estimated_latency_ms: AtomicF32::new(0.0),
            dsp_rtf: AtomicF32::new(0.0),
            drift_ppm: AtomicF32::new(0.0),
            sample_rate_in_hz: AtomicU32::new(0),
            sample_rate_out_hz: AtomicU32::new(0),
            xrun_count: AtomicU64::new(0),
        }
    }

    /// Atomically stores pipeline lifecycle `status`.
    #[inline]
    pub fn set_status(&self, status: PipelineStatus) {
        self.status_code
            .store(encode_status(status), Ordering::Relaxed);
    }

    /// Builds an owned `PipelineTelemetry` snapshot for `pipeline_id`.
    pub fn snapshot(&self, pipeline_id: PipelineId) -> PipelineTelemetry {
        PipelineTelemetry {
            pipeline_id,
            status: decode_status(self.status_code.load(Ordering::Relaxed)),
            input_rms_dbfs: self.input_rms_dbfs.load(),
            output_rms_dbfs: self.output_rms_dbfs.load(),
            attenuation_db: self.attenuation_db.load(),
            vad_speech_prob: self.vad_speech_prob.load(),
            estimated_latency_ms: self.estimated_latency_ms.load(),
            dsp_rtf: self.dsp_rtf.load(),
            drift_ppm: self.drift_ppm.load(),
            sample_rate_in_hz: self.sample_rate_in_hz.load(Ordering::Relaxed),
            sample_rate_out_hz: self.sample_rate_out_hz.load(Ordering::Relaxed),
            xrun_count: self.xrun_count.load(Ordering::Relaxed),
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
