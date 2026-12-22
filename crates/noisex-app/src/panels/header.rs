use eframe::egui::{self, RichText, Stroke};

use crate::panels::suppression_dial::{card_fill, card_stroke};
use crate::strings;
use crate::theme::{lerp_color, DesignTokens};
use noisex_core::{
    EngineError, EngineHandle, EngineTelemetrySnapshot, PipelineStatus, RoutingValidation,
};

/// True when any pipeline is live (`Running`/`Bypassed`) — shared by header + dial centre.
#[must_use]
pub fn is_any_running(telemetry: &EngineTelemetrySnapshot) -> bool {
    matches!(
        telemetry.outbound_tx.status,
        PipelineStatus::Running | PipelineStatus::Bypassed
    ) || matches!(
        telemetry.inbound_rx.status,
        PipelineStatus::Running | PipelineStatus::Bypassed
    )
}

/// Bypass card label (`CR-006`): textual On/Off state, never color alone (`NFR-010`).
#[must_use]
pub fn bypass_card_label(bypassed: bool) -> &'static str {
    if bypassed {
        strings::LABEL_BYPASS_ON
    } else {
        strings::LABEL_BYPASS_OFF
    }
}

/// Top status bar (`CR-006` reskin): gradient header band with status dot + text pill,
/// Start/Stop, Bypass as a labeled card, Refresh Devices, and validation status.
/// Engine calls are identical to the pre-reskin header.
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    telemetry: &EngineTelemetrySnapshot,
) -> Option<EngineError> {
    // Decorative gradient accent strip (sky-elevated -> canvas); no text sits on it.
    let (strip_rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    let painter = ui.painter();
    let steps = 24_u32;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let x0 = strip_rect.left() + strip_rect.width() * (i as f32 / steps as f32);
        let x1 = strip_rect.left() + strip_rect.width() * ((i + 1) as f32 / steps as f32);
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(x0, strip_rect.top()),
                egui::pos2(x1 + 1.0, strip_rect.bottom()),
            ),
            0.0,
            lerp_color(DesignTokens::DIAL_ARC_START, DesignTokens::DIAL_ARC_END, t),
        );
    }

    let first_err = ui
        .horizontal(|ui| {
            let mut local_err: Option<EngineError> = None;
            let is_running = is_any_running(telemetry);

            // Status dot + text pill (dot never stands alone — NFR-010).
            let (dot_text, dot_color) = if is_running {
                ("Running", DesignTokens::STATUS_ACTIVE)
            } else {
                ("Stopped", DesignTokens::TEXT_MUTED)
            };
            let (dot_rect, _) =
                ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            ui.painter()
                .circle_filled(dot_rect.center(), 5.0, dot_color);
            egui::Frame::new()
                .fill(card_fill(is_running))
                .stroke(Stroke::new(1.0, dot_color))
                .corner_radius(DesignTokens::RADIUS_PILL)
                .inner_margin(egui::Margin::symmetric(8, 2))
                .show(ui, |ui| {
                    ui.label(RichText::new(dot_text).color(dot_color).small());
                });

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
            let bypass_frame = egui::Frame::new()
                .fill(card_fill(bypassed))
                .stroke(card_stroke(bypassed))
                .corner_radius(DesignTokens::RADIUS_LG)
                .inner_margin(egui::Margin::same(6));
            let bypass_resp = bypass_frame.show(ui, |ui| ui.button(bypass_card_label(bypassed)));
            if bypass_resp.inner.clicked() {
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
