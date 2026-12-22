use eframe::egui::{self, RichText};

use crate::panels::header::is_any_running;
use crate::panels::suppression_dial::{card_fill, card_stroke};
use crate::strings;
use crate::theme::DesignTokens;
use noisex_core::{
    AppConfig, EngineError, EngineHandle, EngineTelemetrySnapshot, RoutingValidation,
};
use noisex_dsp::DenoiserProfile;

/// Card label for a denoiser profile (`CR-006`): selected state is text (`ON`), never color alone.
#[must_use]
pub fn profile_card_label(profile: DenoiserProfile, selected: bool) -> String {
    let base = match profile {
        DenoiserProfile::Eco => strings::LABEL_ECO,
        DenoiserProfile::Max => strings::LABEL_MAX,
    };
    if selected {
        format!("{base} — {}", strings::LABEL_CARD_ON)
    } else {
        base.to_string()
    }
}

/// Neural Denoiser Profile cards + Suppression Strength circular dial (`US-001`, `CR-006`).
/// The dial centre is the same Start/Stop control as the header (identical semantics).
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    config: &mut AppConfig,
    telemetry: &EngineTelemetrySnapshot,
) -> Option<EngineError> {
    let running = is_any_running(telemetry);
    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            ui.heading("Noise Cancellation");
            let mut local_err: Option<EngineError> = None;
            ui.horizontal(|ui| {
                for profile in [DenoiserProfile::Eco, DenoiserProfile::Max] {
                    let selected = config.dsp.profile == profile;
                    let (tooltip, label) = match profile {
                        DenoiserProfile::Eco => {
                            (strings::TOOLTIP_ECO, profile_card_label(profile, selected))
                        }
                        DenoiserProfile::Max => {
                            (strings::TOOLTIP_MAX, profile_card_label(profile, selected))
                        }
                    };
                    let frame = egui::Frame::new()
                        .fill(card_fill(selected))
                        .stroke(card_stroke(selected))
                        .corner_radius(DesignTokens::RADIUS_LG)
                        .inner_margin(egui::Margin::same(8));
                    let resp = frame.show(ui, |ui| {
                        ui.selectable_label(selected, label).on_hover_text(tooltip)
                    });
                    if resp.inner.clicked() && !selected {
                        engine.set_denoiser_profile(profile);
                        config.dsp.profile = profile;
                    }
                }

                let mut pct = (config.dsp.suppression_strength * 100.0).round();
                let outcome = crate::panels::suppression_dial::show(
                    ui,
                    &mut pct,
                    if running {
                        strings::LABEL_STOP_ENGINE
                    } else {
                        strings::LABEL_START_ENGINE
                    },
                    running || telemetry.routing_validation == RoutingValidation::Valid,
                );
                if outcome.value_changed {
                    let strength = (pct / 100.0).clamp(0.0, 1.0);
                    engine.set_suppression_strength(strength);
                    config.dsp.suppression_strength = strength;
                }
                if outcome.centre_clicked {
                    let res = if running {
                        engine.stop_engine()
                    } else {
                        engine.start_engine()
                    };
                    if let Err(e) = res {
                        local_err = Some(e);
                    }
                }

                ui.label(
                    RichText::new(format!(
                        "Profile: {:?} · Strength: {:.0}%",
                        config.dsp.profile, pct
                    ))
                    .monospace()
                    .small(),
                );
            });
            local_err
        })
        .inner
}
