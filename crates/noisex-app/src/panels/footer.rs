use eframe::egui::{self, RichText};

use crate::theme::DesignTokens;
use noisex_core::{EngineTelemetrySnapshot, PipelineStatus};

/// Bottom diagnostics strip: latency, DSP load, clock drift, XRuns, sample rate (`US-008`).
pub fn draw(ui: &mut egui::Ui, telemetry: &EngineTelemetrySnapshot) {
    let active = if matches!(
        telemetry.outbound_tx.status,
        PipelineStatus::Running | PipelineStatus::Bypassed
    ) {
        &telemetry.outbound_tx
    } else if matches!(
        telemetry.inbound_rx.status,
        PipelineStatus::Running | PipelineStatus::Bypassed
    ) {
        &telemetry.inbound_rx
    } else {
        &telemetry.outbound_tx
    };

    let sr = if active.sample_rate_in_hz > 0 {
        active.sample_rate_in_hz
    } else if active.sample_rate_out_hz > 0 {
        active.sample_rate_out_hz
    } else {
        48_000
    };

    egui::Frame::new()
        .fill(DesignTokens::SURFACE_CARD)
        .corner_radius(DesignTokens::RADIUS_LG)
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "Latency: {:.1} ms · DSP Load: {:.1}% RTF · Clock Drift: {:+.0} ppm · XRuns: {} · {} kHz",
                    active.estimated_latency_ms,
                    active.dsp_rtf * 100.0,
                    active.drift_ppm,
                    active.xrun_count,
                    sr / 1000
                ))
                .monospace()
                .small(),
            );
        });
}
