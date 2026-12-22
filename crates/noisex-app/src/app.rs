use std::time::Duration;

use eframe::egui;
use noisex_audio::AudioEndpointInfo;
use noisex_core::{AppConfig, EngineError, EngineHandle, EngineTelemetrySnapshot, PipelineStatus};

use crate::hotkeys::{HotkeyAction, HotkeyController};
use crate::panels::advanced_drawer::AdvancedUiState;
use crate::single_instance::{SingleInstanceGuard, Wakeup};
use crate::strings;
use crate::tray::{SystemTrayMenu, TrayAction, TrayVisualState};

/// Canonical UI application state (`contracts/ui_contracts.md` → `MainCompactWindow`).
pub struct MainCompactWindow {
    pub engine: EngineHandle,
    pub endpoints: Vec<AudioEndpointInfo>,
    pub config_draft: AppConfig,
    pub telemetry: EngineTelemetrySnapshot,
    pub window_visible: bool,
    pub last_error_toast: Option<EngineError>,
    pub quitting: bool,
    tray: SystemTrayMenu,
    advanced_state: AdvancedUiState,
    instance_guard: Option<SingleInstanceGuard>,
    draw_count: u64,
    hotkeys: HotkeyController,
    tx_muted: bool,
}

impl MainCompactWindow {
    /// Creates a new `MainCompactWindow` bound to `engine` with tray icon attempted on this host.
    pub fn new(engine: EngineHandle) -> Self {
        let endpoints = engine.list_endpoints();
        let config_draft = engine.current_config();
        let telemetry = engine.read_telemetry_snapshot();
        let mut tray = SystemTrayMenu::new();
        tray.set_state(TrayVisualState::from_telemetry(&telemetry));
        let mut hotkeys = HotkeyController::new();
        let hotkey_err = hotkeys
            .apply_bindings(&config_draft.hotkey_bypass, &config_draft.hotkey_tx_mute)
            .err();
        Self {
            engine,
            endpoints,
            config_draft,
            telemetry,
            window_visible: true,
            last_error_toast: hotkey_err,
            quitting: false,
            tray,
            advanced_state: AdvancedUiState::default(),
            instance_guard: None,
            draw_count: 0,
            hotkeys,
            tx_muted: false,
        }
    }

    /// Attaches the single-instance guard so hidden ticks can observe wakeup signals (`DR-008`).
    pub fn set_instance_guard(&mut self, guard: SingleInstanceGuard) {
        self.instance_guard = Some(guard);
    }

    /// Returns the tray controller (exposed for integration wiring/tests).
    pub fn tray(&mut self) -> &mut SystemTrayMenu {
        &mut self.tray
    }

    /// Returns `true` when the window should draw widgets this frame (`NFR-005`).
    pub const fn should_draw(&self) -> bool {
        self.window_visible
    }

    /// Returns the number of frames that actually drew widgets (0 while hidden to tray).
    pub const fn draw_count(&self) -> u64 {
        self.draw_count
    }

    /// Returns `true` when TX Mute is active (`DR-010`).
    pub const fn is_tx_muted(&self) -> bool {
        self.tx_muted
    }

    /// Applies `--minimized` launch semantics (`US-012`, `DR-011`): hide to tray,
    /// and start pipelines iff `auto_start_pipelines` is persisted on.
    pub fn apply_launch_args(&mut self, minimized: bool) {
        if !minimized {
            return;
        }
        self.window_visible = false;
        self.engine.notify_ui_visibility(false);
        if self.config_draft.auto_start_pipelines {
            if let Err(e) = self.engine.start_engine() {
                self.last_error_toast = Some(e);
            }
        }
        self.telemetry = self.engine.read_telemetry_snapshot();
    }

    /// Re-registers hotkeys from the drawer draft and persists bindings via the
    /// engine. On failure the previous OS bindings stay active (`US-011`).
    pub fn apply_hotkey_bindings_from_draft(&mut self) -> Result<(), EngineError> {
        let bypass = self.config_draft.hotkey_bypass.clone();
        let mute = self.config_draft.hotkey_tx_mute.clone();
        self.hotkeys.apply_bindings(&bypass, &mute)?;
        self.engine
            .set_startup_preferences(self.config_draft.launch_at_login, &bypass, &mute)?;
        self.config_draft = self.engine.current_config();
        self.advanced_state.hotkey_bypass_text = self.config_draft.hotkey_bypass.clone();
        self.advanced_state.hotkey_mute_text = self.config_draft.hotkey_tx_mute.clone();
        Ok(())
    }

    fn toggle_bypass(&mut self) {
        let bypassed = matches!(self.telemetry.outbound_tx.status, PipelineStatus::Bypassed)
            || matches!(self.telemetry.inbound_rx.status, PipelineStatus::Bypassed);
        if let Err(e) = self.engine.set_bypass(!bypassed) {
            self.last_error_toast = Some(e);
        }
    }

    fn toggle_tx_mute(&mut self) {
        match self.engine.set_tx_mute(!self.tx_muted) {
            Ok(()) => {
                self.tx_muted = !self.tx_muted;
                self.tray.set_tx_muted(self.tx_muted);
            }
            Err(e) => self.last_error_toast = Some(e),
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

    fn show_window(&mut self, ctx: Option<&egui::Context>) {
        self.window_visible = true;
        self.engine.notify_ui_visibility(true);
        if let Some(ctx) = ctx {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    /// Polls tray + single-instance wakeup without drawing any widgets (`NFR-005` hidden tick).
    pub fn on_hidden_tick(&mut self) {
        self.poll_tray_and_wakeup(None);
    }

    fn poll_tray_and_wakeup(&mut self, ctx: Option<&egui::Context>) {
        // Global hotkeys fire regardless of window visibility (`US-011`).
        while let Some(action) = self.hotkeys.poll_action() {
            match action {
                HotkeyAction::ToggleBypass => self.toggle_bypass(),
                HotkeyAction::ToggleTxMute => self.toggle_tx_mute(),
            }
        }

        match self.tray.poll_action() {
            TrayAction::Open => self.show_window(ctx),
            TrayAction::ToggleBypass => self.toggle_bypass(),
            TrayAction::ToggleTxMute => self.toggle_tx_mute(),
            TrayAction::StartStop => {
                let res = if self.is_any_audio_active() {
                    self.engine.stop_engine()
                } else {
                    self.engine.start_engine()
                };
                if let Err(e) = res {
                    self.last_error_toast = Some(e);
                }
            }
            TrayAction::Quit => {
                let _ = self.engine.stop_engine();
                self.quitting = true;
                if let Some(ctx) = ctx {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            TrayAction::None => {}
        }

        let wake = self
            .instance_guard
            .as_ref()
            .map_or(Wakeup::None, |g| g.check_wakeup());
        // Minimized second launch (US-012) must not unhide; plain launch restores (DR-008).
        if wake == Wakeup::Show && !self.window_visible {
            self.show_window(ctx);
        }
    }

    fn merge_panel_err(&mut self, err: Option<EngineError>) {
        if self.last_error_toast.is_none() {
            self.last_error_toast = err;
        }
    }
}

impl eframe::App for MainCompactWindow {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();

        // 1. Tray menu/icon + single-instance wakeup poll (runs visible and hidden).
        self.poll_tray_and_wakeup(Some(&ctx));
        if self.quitting {
            return;
        }

        // 2. Intercept Close (X) -> hide to system tray instead of exiting (US-009, DR-004).
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.window_visible = false;
            self.engine.notify_ui_visibility(false);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }

        // 3. Hidden to tray: poll-only tick, zero widget draws (NFR-005).
        if !self.window_visible {
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }

        self.draw_count += 1;
        self.telemetry = self.engine.read_telemetry_snapshot();
        self.endpoints = self.engine.list_endpoints();
        self.config_draft = self.engine.current_config();
        let tray_state = TrayVisualState::from_telemetry(&self.telemetry);
        self.tray.set_state(tray_state);
        if self.tx_muted
            && matches!(
                self.telemetry.outbound_tx.status,
                PipelineStatus::Stopped | PipelineStatus::Error
            )
        {
            // Engine resets the mute atomic on start; keep local/tray state in sync.
            self.tx_muted = false;
            self.tray.set_tx_muted(false);
        }

        egui::CentralPanel::default().show(root_ui, |ui| {
            // Decorative gradient canvas (CR-006); opaque cards draw above it,
            // so no text ever sits directly on the gradient.
            crate::theme::paint_vertical_gradient(ui.painter(), ui.max_rect());
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading(strings::APP_TITLE);

                if let Some(err) = self.last_error_toast.clone() {
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            crate::theme::DesignTokens::STATUS_DANGER,
                            format!("{} {}", strings::error_message(err.code), err.message),
                        );
                        if ui.button("Dismiss").clicked() {
                            self.last_error_toast = None;
                        }
                    });
                }

                let err = crate::panels::header::draw(ui, &self.engine, &self.telemetry);
                self.merge_panel_err(err);

                let routing = self.telemetry.routing_validation;
                let err = crate::panels::routing_card::draw(
                    ui,
                    &self.engine,
                    &mut self.config_draft,
                    &self.endpoints.clone(),
                    routing,
                );
                self.merge_panel_err(err);

                let err = crate::panels::dsp_card::draw(
                    ui,
                    &self.engine,
                    &mut self.config_draft,
                    &self.telemetry.clone(),
                );
                self.merge_panel_err(err);

                let monitor_out = self.config_draft.mic_monitor_output.clone();
                let err = crate::panels::meters_strip::draw(
                    ui,
                    &self.engine,
                    &self.telemetry.clone(),
                    monitor_out.as_ref(),
                );
                self.merge_panel_err(err);

                let endpoints_snapshot = self.endpoints.clone();
                let err = crate::panels::advanced_drawer::draw(
                    ui,
                    &self.engine,
                    &mut self.config_draft,
                    &endpoints_snapshot,
                    &mut self.advanced_state,
                );
                self.merge_panel_err(err);

                if self.advanced_state.hotkey_dirty {
                    self.advanced_state.hotkey_dirty = false;
                    if let Err(e) = self.apply_hotkey_bindings_from_draft() {
                        self.last_error_toast = Some(e);
                        // Revert draft texts to the persisted (still-registered) bindings.
                        let persisted = self.engine.current_config();
                        self.config_draft.hotkey_bypass = persisted.hotkey_bypass.clone();
                        self.config_draft.hotkey_tx_mute = persisted.hotkey_tx_mute.clone();
                        self.advanced_state.hotkey_bypass_text = persisted.hotkey_bypass;
                        self.advanced_state.hotkey_mute_text = persisted.hotkey_tx_mute;
                    }
                }

                crate::panels::footer::draw(ui, &self.telemetry.clone());
            });
        });

        if self.is_any_audio_active() {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
}
