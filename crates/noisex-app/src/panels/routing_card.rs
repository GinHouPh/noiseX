use eframe::egui::{self, RichText};

use crate::strings;
use crate::theme::DesignTokens;
use noisex_audio::{AudioEndpointInfo, EndpointDirection};
use noisex_core::{
    AppConfig, EndpointRef, EngineError, EngineHandle, PipelineId, PipelineMode, RoutingValidation,
};

/// Mode card label (`CR-006`): selected state is text (`ON`), never color alone.
#[must_use]
pub fn mode_card_label(mode: PipelineMode, selected: bool) -> String {
    let base = match mode {
        PipelineMode::OutboundOnly => strings::LABEL_OUTBOUND_MIC,
        PipelineMode::InboundOnly => strings::LABEL_INBOUND_CALLERS,
        PipelineMode::Bidirectional => strings::LABEL_BIDIRECTIONAL_BOTH,
    };
    if selected {
        format!("{base} — {}", strings::LABEL_CARD_ON)
    } else {
        base.to_string()
    }
}

/// Formats an endpoint dropdown label with sample rate and `[Virtual Cable]` badge (`US-005`).
#[must_use]
pub fn endpoint_label(info: &AudioEndpointInfo) -> String {
    let badge = if info.is_virtual_cable {
        " [Virtual Cable]"
    } else {
        ""
    };
    format!(
        "{} • {} kHz{}",
        info.display_name,
        info.default_sample_rate_hz / 1000,
        badge
    )
}

fn selected_label(
    current: &Option<EndpointRef>,
    endpoints: &[AudioEndpointInfo],
    direction: EndpointDirection,
) -> String {
    match current {
        Some(ep_ref) => endpoints
            .iter()
            .find(|e| {
                e.direction == direction
                    && (e.device_id == ep_ref.device_id || e.display_name == ep_ref.display_name)
            })
            .map_or_else(|| ep_ref.display_name.clone(), endpoint_label),
        None => "Select device…".to_string(),
    }
}

fn endpoint_combo(
    ui: &mut egui::Ui,
    salt: &str,
    label: &str,
    current: &Option<EndpointRef>,
    endpoints: &[AudioEndpointInfo],
    direction: EndpointDirection,
) -> Option<EndpointRef> {
    let mut chosen: Option<EndpointRef> = None;
    ui.horizontal(|ui| {
        ui.label(label);
        let text = selected_label(current, endpoints, direction);
        egui::ComboBox::from_id_salt(salt)
            .selected_text(text)
            .show_ui(ui, |ui| {
                for ep_info in endpoints.iter().filter(|e| e.direction == direction) {
                    let is_selected = current.as_ref().is_some_and(|c| {
                        c.device_id == ep_info.device_id || c.display_name == ep_info.display_name
                    });
                    let label_text = endpoint_label(ep_info);
                    if ui.selectable_label(is_selected, label_text).clicked() {
                        chosen = Some(EndpointRef::from_info(ep_info));
                    }
                }
            });
    });
    chosen
}

/// Pipeline Mode selector + per-pipeline endpoint routing card (`US-003`, `US-005`, `US-006`).
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    config: &mut AppConfig,
    endpoints: &[AudioEndpointInfo],
    routing_validation: RoutingValidation,
) -> Option<EngineError> {
    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            let mut first_err: Option<EngineError> = None;
            ui.heading("Routing");
            let mode_err = ui
                .horizontal(|ui| {
                    let mut local_err: Option<EngineError> = None;
                    for mode in [
                        PipelineMode::OutboundOnly,
                        PipelineMode::InboundOnly,
                        PipelineMode::Bidirectional,
                    ] {
                        let selected = config.pipeline_mode == mode;
                        let label = mode_card_label(mode, selected);
                        let card = egui::Frame::new()
                            .fill(crate::panels::suppression_dial::card_fill(selected))
                            .stroke(crate::panels::suppression_dial::card_stroke(selected))
                            .corner_radius(crate::theme::DesignTokens::RADIUS_LG)
                            .inner_margin(egui::Margin::same(6));
                        let resp = card.show(ui, |ui| {
                            ui.selectable_label(selected, label)
                        });
                        if resp.inner.clicked() && !selected {
                            match engine.set_pipeline_mode(mode) {
                                Ok(()) => config.pipeline_mode = mode,
                                Err(e) => {
                                    if local_err.is_none() {
                                        local_err = Some(e);
                                    }
                                }
                            }
                        }
                    }
                    local_err
                })
                .inner;
            if first_err.is_none() {
                first_err = mode_err;
            }

        let show_tx = matches!(
            config.pipeline_mode,
            PipelineMode::OutboundOnly | PipelineMode::Bidirectional
        );
        let show_rx = matches!(
            config.pipeline_mode,
            PipelineMode::InboundOnly | PipelineMode::Bidirectional
        );

        if show_tx {
            if let Some(new_in) = endpoint_combo(
                ui,
                "tx-input",
                strings::LABEL_TX_INPUT,
                &config.outbound_tx.input_device,
                endpoints,
                EndpointDirection::Input,
            ) {
                let mut pair = config.outbound_tx.clone();
                pair.input_device = Some(new_in.clone());
                if let Err(e) = engine.set_pipeline_endpoints(PipelineId::OutboundTx, pair.clone()) {
                    first_err = first_err.or(Some(e));
                } else {
                    config.outbound_tx = pair;
                }
            }
            if let Some(new_out) = endpoint_combo(
                ui,
                "tx-output",
                strings::LABEL_TX_OUTPUT,
                &config.outbound_tx.output_device,
                endpoints,
                EndpointDirection::Output,
            ) {
                let mut pair = config.outbound_tx.clone();
                pair.output_device = Some(new_out.clone());
                if let Err(e) = engine.set_pipeline_endpoints(PipelineId::OutboundTx, pair.clone()) {
                    first_err = first_err.or(Some(e));
                } else {
                    config.outbound_tx = pair;
                }
            }
        }

        if show_rx {
            if let Some(new_in) = endpoint_combo(
                ui,
                "rx-input",
                strings::LABEL_RX_INPUT,
                &config.inbound_rx.input_device,
                endpoints,
                EndpointDirection::Input,
            ) {
                let mut pair = config.inbound_rx.clone();
                pair.input_device = Some(new_in.clone());
                if let Err(e) = engine.set_pipeline_endpoints(PipelineId::InboundRx, pair.clone()) {
                    first_err = first_err.or(Some(e));
                } else {
                    config.inbound_rx = pair;
                }
            }
            if let Some(new_out) = endpoint_combo(
                ui,
                "rx-output",
                strings::LABEL_RX_OUTPUT,
                &config.inbound_rx.output_device,
                endpoints,
                EndpointDirection::Output,
            ) {
                let mut pair = config.inbound_rx.clone();
                pair.output_device = Some(new_out.clone());
                if let Err(e) = engine.set_pipeline_endpoints(PipelineId::InboundRx, pair.clone()) {
                    first_err = first_err.or(Some(e));
                } else {
                    config.inbound_rx = pair;
                }
            }
        }

        if routing_validation != RoutingValidation::Valid {
            let guidance = match routing_validation {
                RoutingValidation::InvalidSingleCableBidirectional => {
                    "Bidirectional mode requires two separate virtual cables (for example VB-Cable A and VB-Cable B) to prevent a feedback loop."
                }
                RoutingValidation::InvalidFeedbackLoop => {
                    "Selected devices form a feedback loop — choose a different output device."
                }
                RoutingValidation::InvalidMultipleAsioDrivers => {
                    "Windows ASIO allows only one ASIO driver at a time — pair ASIO input with a WASAPI virtual cable output."
                }
                RoutingValidation::InvalidMissingDevice | RoutingValidation::Valid => {
                    "Select both an input and output audio device for the active pipeline."
                }
            };
            ui.label(
                RichText::new(guidance)
                    .color(DesignTokens::STATUS_DANGER)
                    .small(),
            );
        }

            first_err
        })
        .inner
}
