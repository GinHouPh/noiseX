use eframe::egui::{self, RichText};

use crate::panels::skeuo::toggle_switch;
use crate::strings;
use crate::theme::DesignTokens;
use noisex_core::{
    EndpointRef, EngineError, EngineHandle, EngineTelemetrySnapshot, MicMonitorStatus,
    PipelineStatus,
};

fn dbfs_to_frac(dbfs: f32) -> f32 {
    ((dbfs.clamp(-96.0, 0.0)) + 96.0) / 96.0
}

fn meter_row(ui: &mut egui::Ui, label: &str, value_dbfs: f32, fill: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(label);
        let frac = dbfs_to_frac(value_dbfs);
        ui.add(
            egui::ProgressBar::new(frac)
                .desired_width(180.0)
                .desired_height(12.0)
                .fill(fill)
                .text(
                    RichText::new(format!("{value_dbfs:.1} dB"))
                        .monospace()
                        .small(),
                ),
        );
    });
}

/// Live input/output/reduction meters + `"Test Mic"` (Mic Monitor) toggle (`US-008`).
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    telemetry: &EngineTelemetrySnapshot,
    monitor_output: Option<&EndpointRef>,
) -> Option<EngineError> {
    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            let mut first_err: Option<EngineError> = None;
            let btn_err = ui
                .horizontal(|ui| {
                    let mut local_err: Option<EngineError> = None;
                    let monitor_active = telemetry.mic_monitor_status == MicMonitorStatus::Active;
                    let test_label = if monitor_active {
                        format!(
                            "Stop Test ({:.0}s)",
                            telemetry.mic_monitor_remaining_secs.ceil()
                        )
                    } else {
                        strings::LABEL_TEST_MIC.to_string()
                    };
                    // Pill toggle (`CR-008`): knob + ON/OFF track text mirror the monitor
                    // state; the adjacent label keeps the countdown wording (`US-008`).
                    ui.label(test_label);
                    let mut monitor_target = monitor_active;
                    if toggle_switch(ui, &mut monitor_target, true, strings::LABEL_TEST_MIC)
                        && monitor_target != monitor_active
                    {
                        let res = if monitor_target {
                            engine.set_mic_monitor(true, monitor_output.cloned())
                        } else {
                            engine.set_mic_monitor(false, None)
                        };
                        if let Err(e) = res {
                            local_err = Some(e);
                        }
                    }
                    if monitor_active {
                        ui.label(
                            RichText::new(
                                "Self-test active — auto-stops in 60s or when window closes",
                            )
                            .color(DesignTokens::STATUS_WARNING)
                            .small(),
                        );
                    }
                    local_err
                })
                .inner;
            if first_err.is_none() {
                first_err = btn_err;
            }

            // Prefer TX meters; fall back to RX when TX is stopped.
            let active = if matches!(
                telemetry.outbound_tx.status,
                PipelineStatus::Running | PipelineStatus::Bypassed
            ) {
                &telemetry.outbound_tx
            } else {
                &telemetry.inbound_rx
            };

            meter_row(
                ui,
                strings::LABEL_INPUT_LEVEL,
                active.input_rms_dbfs,
                DesignTokens::ACCENT_PRIMARY,
            );
            meter_row(
                ui,
                strings::LABEL_OUTPUT_LEVEL,
                active.output_rms_dbfs,
                DesignTokens::STATUS_ACTIVE,
            );

            ui.horizontal(|ui| {
                ui.label(strings::LABEL_NOISE_REMOVED);
                let frac = (active.attenuation_db.clamp(0.0, 30.0)) / 30.0;
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_width(180.0)
                        .desired_height(12.0)
                        .fill(DesignTokens::STATUS_ACTIVE)
                        .text(
                            RichText::new(format!("-{:.1} dB", active.attenuation_db))
                                .monospace()
                                .small(),
                        ),
                );
            });

            first_err
        })
        .inner
}
