use std::time::Duration;

use eframe::egui;
use noisex_audio::AudioEndpointInfo;
use noisex_core::{AppConfig, EngineError, EngineHandle, EngineTelemetrySnapshot, PipelineStatus};

use crate::panels::advanced_drawer::AdvancedUiState;
use crate::single_instance::SingleInstanceGuard;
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
}

impl MainCompactWindow {
    /// Creates a new `MainCompactWindow` bound to `engine` with tray icon attempted on this host.
    pub fn new(engine: EngineHandle) -> Self {
        let endpoints = engine.list_endpoints();
        let config_draft = engine.current_config();
        let telemetry = engine.read_telemetry_snapshot();
        let mut tray = SystemTrayMenu::new();
        tray.set_state(TrayVisualState::from_telemetry(&telemetry));
        Self {
            engine,
            endpoints,
            config_draft,
            telemetry,
            window_visible: true,
            last_error_toast: None,
            quitting: false,
            tray,
            advanced_state: AdvancedUiState::default(),
            instance_guard: None,
            draw_count: 0,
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
        match self.tray.poll_action() {
            TrayAction::Open => self.show_window(ctx),
            TrayAction::ToggleBypass => {
                let bypassed =
                    matches!(self.telemetry.outbound_tx.status, PipelineStatus::Bypassed)
                        || matches!(self.telemetry.inbound_rx.status, PipelineStatus::Bypassed);
                if let Err(e) = self.engine.set_bypass(!bypassed) {
                    self.last_error_toast = Some(e);
                }
            }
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
            .is_some_and(|g| g.check_and_clear_wakeup());
        if wake && !self.window_visible {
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

        egui::CentralPanel::default().show(root_ui, |ui| {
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

                let err = crate::panels::dsp_card::draw(ui, &self.engine, &mut self.config_draft);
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
