use std::time::Duration;

use eframe::egui;
use noisex_audio::AudioEndpointInfo;
use noisex_core::{AppConfig, EngineError, EngineHandle, EngineTelemetrySnapshot, PipelineStatus};

/// Canonical UI application state (`contracts/ui_contracts.md` → `MainCompactWindow`).
pub struct MainCompactWindow {
    pub engine: EngineHandle,
    pub endpoints: Vec<AudioEndpointInfo>,
    pub config_draft: AppConfig,
    pub telemetry: EngineTelemetrySnapshot,
    pub window_visible: bool,
    pub last_error_toast: Option<EngineError>,
    pub quitting: bool,
}

impl MainCompactWindow {
    /// Creates a new `MainCompactWindow` bound to `engine`.
    pub fn new(engine: EngineHandle) -> Self {
        let endpoints = engine.list_endpoints();
        let config_draft = engine.current_config();
        let telemetry = engine.read_telemetry_snapshot();
        Self {
            engine,
            endpoints,
            config_draft,
            telemetry,
            window_visible: true,
            last_error_toast: None,
            quitting: false,
        }
    }

    fn is_any_audio_active(&self) -> bool {
        matches!(
            self.telemetry.outbound_tx.status,
            PipelineStatus::Running | PipelineStatus::Bypassed
        ) || matches!(
            self.telemetry.inbound_rx.status,
            PipelineStatus::Running | PipelineStatus::Bypassed
        )
    }
}

impl eframe::App for MainCompactWindow {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();

        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.window_visible = false;
            self.engine.notify_ui_visibility(false);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            return;
        }

        if !self.window_visible {
            return;
        }

        self.telemetry = self.engine.read_telemetry_snapshot();

        egui::CentralPanel::default().show(root_ui, |ui| {
            ui.heading("noiseX — Voice Call Noise Cancellation");
            ui.label(format!(
                "Mode: {:?} | Profile: {:?} | Devices discovered: {}",
                self.config_draft.pipeline_mode,
                self.config_draft.dsp.profile,
                self.endpoints.len()
            ));
            if let Some(err) = &self.last_error_toast {
                ui.colored_label(egui::Color32::LIGHT_RED, &err.message);
            }
        });

        if self.is_any_audio_active() {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
}
