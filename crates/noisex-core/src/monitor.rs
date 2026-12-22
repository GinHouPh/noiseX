use std::sync::Arc;

use noisex_audio::{AudioBackend, AudioEndpointInfo};
use noisex_dsp::AtomicDspParams;

use crate::config::{PipelineEndpointConfig, PipelineId, RxChannelMode};
use crate::error::EngineError;
use crate::pipeline::{AudioPipeline, AudioPipelineHandle};

/// Owns the optional `"Hear Myself"` (`Mic Monitor`) tee pipeline (`WF-002`, `DR-004`).
///
/// The monitor is a dedicated `AudioPipeline` (TX input device -> physical playback device)
/// sharing the engine's wait-free DSP parameters, so toggling Bypass or changing profile/strength
/// is instantly audible in headphones for A/B comparison (`US-008` Edge case).
#[derive(Default)]
pub struct MicMonitorController {
    pipeline: Option<AudioPipelineHandle>,
}

impl MicMonitorController {
    /// Creates an idle monitor controller with no active pipeline.
    pub fn new() -> Self {
        Self { pipeline: None }
    }

    /// Returns `true` while a monitor pipeline handle is held.
    pub fn is_active(&self) -> bool {
        self.pipeline.is_some()
    }

    /// Starts the monitor tee pipeline from `pair` (TX input -> monitor playback output).
    pub fn start(
        &mut self,
        backend: Arc<dyn AudioBackend>,
        pair: &PipelineEndpointConfig,
        catalog: &[AudioEndpointInfo],
        params: Arc<AtomicDspParams>,
    ) -> Result<(), EngineError> {
        self.stop();
        let handle = AudioPipeline::start(
            backend,
            PipelineId::OutboundTx,
            pair,
            catalog,
            params,
            RxChannelMode::MonoCentered,
            false, // DR-010: TX Mute never silences the local Mic Monitor tee
        )?;
        self.pipeline = Some(handle);
        Ok(())
    }

    /// Stops the monitor tee pipeline if running, joining its MMCSS worker.
    pub fn stop(&mut self) {
        if let Some(handle) = self.pipeline.take() {
            handle.stop();
        }
    }

    /// Returns live telemetry of the monitor pipeline, if active.
    pub fn telemetry(&self) -> Option<Arc<crate::telemetry::LivePipelineTelemetry>> {
        self.pipeline.as_ref().map(|h| h.telemetry())
    }
}
