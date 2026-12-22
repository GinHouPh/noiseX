use eframe::egui::{self, RichText};

use noisex_audio::{AudioEndpointInfo, AudioHostKind, EndpointDirection};
use noisex_core::{
    AppConfig, DspConfig, EndpointRef, EngineError, EngineHandle, PipelineId, RxChannelMode,
};

/// Local Advanced Drawer UI state (host selections per pipeline).
#[derive(Debug, Clone)]
pub struct AdvancedUiState {
    pub tx_host: AudioHostKind,
    pub rx_host: AudioHostKind,
    /// Draft hotkey-binding texts (seeded from persisted config on first draw).
    pub hotkey_bypass_text: String,
    pub hotkey_mute_text: String,
    /// Set when a hotkey text field loses focus after edits; the window then
    /// re-registers + persists via `apply_hotkey_bindings_from_draft`.
    pub hotkey_dirty: bool,
    hotkey_text_init: bool,
}

impl Default for AdvancedUiState {
    fn default() -> Self {
        Self {
            tx_host: AudioHostKind::Wasapi,
            rx_host: AudioHostKind::Wasapi,
            hotkey_bypass_text: String::new(),
            hotkey_mute_text: String::new(),
            hotkey_dirty: false,
            hotkey_text_init: false,
        }
    }
}

fn persist_dsp(
    engine: &EngineHandle,
    config: &mut AppConfig,
    dsp: DspConfig,
    rx_mode: RxChannelMode,
) -> Option<EngineError> {
    match engine.set_advanced_dsp(dsp.clone(), rx_mode) {
        Ok(()) => {
            config.dsp = dsp;
            config.rx_channel_mode = rx_mode;
            None
        }
        Err(e) => Some(e),
    }
}

fn host_selector(ui: &mut egui::Ui, label: &str, current: &mut AudioHostKind) {
    ui.horizontal(|ui| {
        ui.label(label);
        for (host, text) in [
            (AudioHostKind::Wasapi, "WASAPI"),
            (AudioHostKind::Asio, "ASIO"),
        ] {
            let selected = *current == host;
            if ui.selectable_label(selected, text).clicked() {
                *current = host;
            }
        }
    });
}

fn buffer_selector(
    ui: &mut egui::Ui,
    salt: &str,
    label: &str,
    current: &Option<EndpointRef>,
    current_frames: Option<u32>,
    endpoints: &[AudioEndpointInfo],
    direction: EndpointDirection,
) -> Option<u32> {
    let mut chosen: Option<u32> = None;
    let _ = current;
    let _ = endpoints;
    let _ = direction;
    let current_val = current_frames.unwrap_or(192);
    ui.horizontal(|ui| {
        ui.label(label);
        egui::ComboBox::from_id_salt(salt)
            .selected_text(format!("{current_val} frames"))
            .show_ui(ui, |ui| {
                for frames in [128_u32, 192, 240, 480, 960] {
                    if ui
                        .selectable_label(current_val == frames, format!("{frames} frames"))
                        .clicked()
                    {
                        chosen = Some(frames);
                    }
                }
            });
    });
    chosen
}

/// Collapsible Advanced Drawer: hosts, buffers, RX channel mode, HPF, VAD gate, limiter, monitor output.
pub fn draw(
    ui: &mut egui::Ui,
    engine: &EngineHandle,
    config: &mut AppConfig,
    endpoints: &[AudioEndpointInfo],
    state: &mut AdvancedUiState,
) -> Option<EngineError> {
    egui::CollapsingHeader::new("Advanced")
        .default_open(config.ui_advanced_open)
        .show(ui, |ui| {
            let mut first_err: Option<EngineError> = None;
            host_selector(ui, "TX Host:", &mut state.tx_host);
            host_selector(ui, "RX Host:", &mut state.rx_host);

            // Buffer sizes per pipeline (preserves selected devices).
            if let Some(frames) = buffer_selector(
                ui,
                "tx-buffer",
                "TX Buffer:",
                &config.outbound_tx.input_device,
                config.outbound_tx.preferred_buffer_frames,
                endpoints,
                EndpointDirection::Input,
            ) {
                let mut pair = config.outbound_tx.clone();
                pair.preferred_buffer_frames = Some(frames);
                if let Err(e) = engine.set_pipeline_endpoints(PipelineId::OutboundTx, pair.clone())
                {
                    first_err = first_err.or(Some(e));
                } else {
                    config.outbound_tx = pair;
                }
            }
            if let Some(frames) = buffer_selector(
                ui,
                "rx-buffer",
                "RX Buffer:",
                &config.inbound_rx.input_device,
                config.inbound_rx.preferred_buffer_frames,
                endpoints,
                EndpointDirection::Input,
            ) {
                let mut pair = config.inbound_rx.clone();
                pair.preferred_buffer_frames = Some(frames);
                if let Err(e) = engine.set_pipeline_endpoints(PipelineId::InboundRx, pair.clone()) {
                    first_err = first_err.or(Some(e));
                } else {
                    config.inbound_rx = pair;
                }
            }

            // RX Channel Mode (US-004)
            let rx_mode_err = ui
                .horizontal(|ui| {
                    let mut local_err: Option<EngineError> = None;
                    ui.label("RX Channel Mode:");
                    for (mode, text) in [
                        (RxChannelMode::MonoCentered, "MonoCentered"),
                        (RxChannelMode::DualStereo, "DualStereo"),
                    ] {
                        let selected = config.rx_channel_mode == mode;
                        if ui.selectable_label(selected, text).clicked() && !selected {
                            let err = persist_dsp(engine, config, config.dsp.clone(), mode);
                            if local_err.is_none() {
                                local_err = err;
                            }
                        }
                    }
                    local_err
                })
                .inner;
            if first_err.is_none() {
                first_err = rx_mode_err;
            }

            // High-Pass Filter toggle + cutoff (DR-007: 60..120 Hz)
            let mut hpf_enabled = config.dsp.hpf_enabled;
            if ui
                .checkbox(&mut hpf_enabled, "80 Hz Rumble High-Pass Filter")
                .changed()
            {
                let mut dsp = config.dsp.clone();
                dsp.hpf_enabled = hpf_enabled;
                let err = persist_dsp(engine, config, dsp, config.rx_channel_mode);
                first_err = first_err.or(err);
            }
            let mut cutoff = config.dsp.hpf_cutoff_hz;
            let cutoff_text = format!("{cutoff:.0} Hz");
            if ui
                .add(egui::Slider::new(&mut cutoff, 60.0..=120.0).text(cutoff_text))
                .changed()
            {
                let mut dsp = config.dsp.clone();
                dsp.hpf_cutoff_hz = cutoff;
                let err = persist_dsp(engine, config, dsp, config.rx_channel_mode);
                first_err = first_err.or(err);
            }

            // VAD Noise Gate toggle + threshold (DR-007: -70..-20 dBFS)
            let mut gate_enabled = config.dsp.vad_gate_enabled;
            if ui.checkbox(&mut gate_enabled, "VAD Voice Gate").changed() {
                let mut dsp = config.dsp.clone();
                dsp.vad_gate_enabled = gate_enabled;
                let err = persist_dsp(engine, config, dsp, config.rx_channel_mode);
                first_err = first_err.or(err);
            }
            let mut gate_db = config.dsp.vad_gate_threshold_dbfs;
            let gate_text = format!("{gate_db:.0} dBFS");
            if ui
                .add(egui::Slider::new(&mut gate_db, -70.0..=-20.0).text(gate_text))
                .changed()
            {
                let mut dsp = config.dsp.clone();
                dsp.vad_gate_threshold_dbfs = gate_db;
                let err = persist_dsp(engine, config, dsp, config.rx_channel_mode);
                first_err = first_err.or(err);
            }

            // Soft Limiter Ceiling (DR-007: -6.0..-0.1 dBFS)
            let mut limiter_db = config.dsp.limiter_ceiling_dbfs;
            let limiter_text = format!("{limiter_db:.1} dBFS");
            if ui
                .add(egui::Slider::new(&mut limiter_db, -6.0..=-0.1).text(limiter_text))
                .changed()
            {
                let mut dsp = config.dsp.clone();
                dsp.limiter_ceiling_dbfs = limiter_db;
                let err = persist_dsp(engine, config, dsp, config.rx_channel_mode);
                first_err = first_err.or(err);
            }

            // Mic Monitor output device (physical playback preferred; validator guards loops)
            let monitor_err = ui
                .horizontal(|ui| {
                    let mut local_err: Option<EngineError> = None;
                    ui.label("Mic Monitor Output:");
                    let selected_text = config
                        .mic_monitor_output
                        .as_ref()
                        .map_or_else(|| "Select device…".to_string(), |r| r.display_name.clone());
                    let combo_err = egui::ComboBox::from_id_salt("monitor-output")
                        .selected_text(selected_text)
                        .show_ui(ui, |ui| {
                            let mut inner_err: Option<EngineError> = None;
                            for ep_info in endpoints
                                .iter()
                                .filter(|e| e.direction == EndpointDirection::Output)
                            {
                                let label = crate::panels::routing_card::endpoint_label(ep_info);
                                if ui.selectable_label(false, label).clicked() {
                                    config.mic_monitor_output =
                                        Some(EndpointRef::from_info(ep_info));
                                    // Persist via advanced-DSP save (config flush).
                                    let err = persist_dsp(
                                        engine,
                                        config,
                                        config.dsp.clone(),
                                        config.rx_channel_mode,
                                    );
                                    if inner_err.is_none() {
                                        inner_err = err;
                                    }
                                }
                            }
                            inner_err
                        })
                        .inner
                        .flatten();
                    if local_err.is_none() {
                        local_err = combo_err;
                    }
                    local_err
                })
                .inner;
            if first_err.is_none() {
                first_err = monitor_err;
            }

            // Keyboard shortcuts (US-011): draft texts seeded once from persisted
            // config; focus-loss marks dirty and the window re-registers + persists.
            if !state.hotkey_text_init {
                state.hotkey_bypass_text.clone_from(&config.hotkey_bypass);
                state.hotkey_mute_text.clone_from(&config.hotkey_tx_mute);
                state.hotkey_text_init = true;
            }
            ui.label("Keyboard Shortcuts:");
            ui.horizontal(|ui| {
                ui.label("Bypass:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut state.hotkey_bypass_text)
                        .desired_width(140.0)
                        .hint_text("Ctrl+Alt+B"),
                );
                if resp.lost_focus() && resp.changed() {
                    config.hotkey_bypass = state.hotkey_bypass_text.clone();
                    state.hotkey_dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("TX Mute:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut state.hotkey_mute_text)
                        .desired_width(140.0)
                        .hint_text("Ctrl+Alt+M"),
                );
                if resp.lost_focus() && resp.changed() {
                    config.hotkey_tx_mute = state.hotkey_mute_text.clone();
                    state.hotkey_dirty = true;
                }
            });
            ui.label(RichText::new("Press Enter or click away to apply. Empty = unbound.").small());

            // Start with Windows (US-012, DR-011): HKCU Run toggle, persisted via engine.
            let mut launch_at_login = config.launch_at_login;
            if ui
                .checkbox(
                    &mut launch_at_login,
                    "Start with Windows (minimized to tray)",
                )
                .changed()
            {
                let exe = std::env::current_exe().unwrap_or_default();
                let reg_result = crate::startup::set_launch_at_login(launch_at_login, &exe);
                let persist_result = reg_result.and_then(|()| {
                    engine.set_startup_preferences(
                        launch_at_login,
                        &config.hotkey_bypass,
                        &config.hotkey_tx_mute,
                    )
                });
                match persist_result {
                    Ok(()) => config.launch_at_login = launch_at_login,
                    Err(e) => {
                        // Roll the registry back to the persisted state.
                        let _ = crate::startup::set_launch_at_login(config.launch_at_login, &exe);
                        if first_err.is_none() {
                            first_err = Some(e);
                        }
                    }
                }
            }

            ui.label(
                RichText::new(format!(
                    "TX host: {:?} · RX host: {:?}",
                    state.tx_host, state.rx_host
                ))
                .small(),
            );
            first_err
        })
        .body_returned
        .flatten()
}
