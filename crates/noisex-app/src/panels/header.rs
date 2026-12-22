use eframe::egui::{self, RichText};

use crate::strings;
use crate::theme::DesignTokens;
use noisex_core::{
    EngineError, EngineHandle, EngineTelemetrySnapshot, PipelineStatus, RoutingValidation,
};

/// Top status bar: Start/Stop Engine, Bypass switch, Refresh Devices, and validation status.
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    telemetry: &EngineTelemetrySnapshot,
) -> Option<EngineError> {
    let first_err = ui
        .horizontal(|ui| {
            let mut local_err: Option<EngineError> = None;

            let is_running = matches!(
                telemetry.outbound_tx.status,
                PipelineStatus::Running | PipelineStatus::Bypassed
            ) || matches!(
                telemetry.inbound_rx.status,
                PipelineStatus::Running | PipelineStatus::Bypassed
            );

            let start_label = if is_running {
                strings::LABEL_STOP_ENGINE
            } else {
                strings::LABEL_START_ENGINE
            };
            let start_enabled =
                is_running || telemetry.routing_validation == RoutingValidation::Valid;
            if ui
                .add_enabled(start_enabled, egui::Button::new(start_label))
                .clicked()
            {
                let res = if is_running {
                    engine.stop_engine()
                } else {
                    engine.start_engine()
                };
                if let Err(e) = res {
                    local_err = Some(e);
                }
            }

            let bypassed = matches!(telemetry.outbound_tx.status, PipelineStatus::Bypassed)
                || matches!(telemetry.inbound_rx.status, PipelineStatus::Bypassed);
            let bypass_label = if bypassed {
                strings::LABEL_BYPASS_ON
            } else {
                strings::LABEL_BYPASS_OFF
            };
            if ui.button(bypass_label).clicked() {
                if let Err(e) = engine.set_bypass(!bypassed) {
                    if local_err.is_none() {
                        local_err = Some(e);
                    }
                }
            }

            if ui.button(strings::LABEL_REFRESH_DEVICES).clicked() {
                if let Err(e) = engine.refresh_endpoints() {
                    if local_err.is_none() {
                        local_err = Some(e);
                    }
                }
            }

            local_err
        })
        .inner;

    let status_text = match telemetry.routing_validation {
        RoutingValidation::Valid => "Routing: Valid",
        RoutingValidation::InvalidMissingDevice => "Routing: Missing device",
        RoutingValidation::InvalidFeedbackLoop => "Routing: Feedback loop blocked",
        RoutingValidation::InvalidSingleCableBidirectional => {
            "Routing: Bidirectional needs two virtual cables"
        }
        RoutingValidation::InvalidMultipleAsioDrivers => "Routing: Multiple ASIO drivers blocked",
    };
    let status_color = if telemetry.routing_validation == RoutingValidation::Valid {
        DesignTokens::STATUS_ACTIVE
    } else {
        DesignTokens::STATUS_WARNING
    };
    ui.label(RichText::new(status_text).color(status_color).small());

    if let Some(banner) = &telemetry.active_warning_banner {
        ui.colored_label(DesignTokens::STATUS_WARNING, banner);
    }

    first_err
}
