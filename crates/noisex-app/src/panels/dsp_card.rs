use eframe::egui::{self, RichText};

use crate::strings;
use noisex_core::{AppConfig, EngineError, EngineHandle};
use noisex_dsp::DenoiserProfile;

/// Neural Denoiser Profile selector + Suppression Strength slider (`US-001`).
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    config: &mut AppConfig,
) -> Option<EngineError> {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.heading("Noise Cancellation");
        ui.horizontal(|ui| {
            let eco_selected = matches!(config.dsp.profile, DenoiserProfile::Eco);
            if ui
                .selectable_label(eco_selected, strings::LABEL_ECO)
                .on_hover_text(strings::TOOLTIP_ECO)
                .clicked()
                && !eco_selected
            {
                engine.set_denoiser_profile(DenoiserProfile::Eco);
                config.dsp.profile = DenoiserProfile::Eco;
            }
            let max_selected = matches!(config.dsp.profile, DenoiserProfile::Max);
            if ui
                .selectable_label(max_selected, strings::LABEL_MAX)
                .on_hover_text(strings::TOOLTIP_MAX)
                .clicked()
                && !max_selected
            {
                engine.set_denoiser_profile(DenoiserProfile::Max);
                config.dsp.profile = DenoiserProfile::Max;
            }
        });

        let mut pct = (config.dsp.suppression_strength * 100.0).round();
        ui.horizontal(|ui| {
            ui.label(strings::LABEL_STRENGTH);
            let pct_text = format!("{pct:.0}%");
            let slider = egui::Slider::new(&mut pct, 0.0..=100.0)
                .text(pct_text)
                .suffix("%");
            if ui.add(slider).changed() {
                let strength = (pct / 100.0).clamp(0.0, 1.0);
                engine.set_suppression_strength(strength);
                config.dsp.suppression_strength = strength;
            }
        });

        ui.label(
            RichText::new(format!(
                "Profile: {:?} · Strength: {:.0}%",
                config.dsp.profile, pct
            ))
            .monospace()
            .small(),
        );
    });

    None
}
