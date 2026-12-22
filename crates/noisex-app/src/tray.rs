use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

use noisex_core::{EngineTelemetrySnapshot, PipelineStatus};

/// Semantic action requested via the Windows system tray (`contracts/ui_contracts.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    None,
    Open,
    ToggleBypass,
    ToggleTxMute,
    StartStop,
    Quit,
}

/// Visual tray icon state (distinct color + tooltip text, never color alone — `NFR-010`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayVisualState {
    Stopped,
    Active,
    Bypassed,
    Error,
}

impl TrayVisualState {
    /// Derives tray visual state from live engine telemetry.
    #[must_use]
    pub fn from_telemetry(telemetry: &EngineTelemetrySnapshot) -> Self {
        let statuses = [telemetry.outbound_tx.status, telemetry.inbound_rx.status];
        if statuses.iter().any(|s| {
            matches!(
                s,
                PipelineStatus::DegradedDeviceLost | PipelineStatus::Error
            )
        }) {
            Self::Error
        } else if statuses
            .iter()
            .any(|s| matches!(s, PipelineStatus::Bypassed))
        {
            Self::Bypassed
        } else if statuses
            .iter()
            .any(|s| matches!(s, PipelineStatus::Running))
        {
            Self::Active
        } else {
            Self::Stopped
        }
    }

    const fn tooltip(self) -> &'static str {
        match self {
            Self::Stopped => "noiseX — Stopped",
            Self::Active => "noiseX — Active",
            Self::Bypassed => "noiseX — Bypassed",
            Self::Error => "noiseX — Audio Device Disconnected",
        }
    }

    const fn status_text(self) -> &'static str {
        match self {
            Self::Stopped => "Status: Stopped",
            Self::Active => "Status: Active",
            Self::Bypassed => "Status: Bypassed",
            Self::Error => "Status: Device Disconnected",
        }
    }

    fn icon(self) -> Option<Icon> {
        let (r, g, b) = match self {
            Self::Stopped => (0x64_u8, 0x74_u8, 0x8B_u8),
            Self::Active => (0x34, 0xD3, 0x99),
            Self::Bypassed => (0xFB, 0xBF, 0x24),
            Self::Error => (0xF8, 0x71, 0x71),
        };
        let size = 32_u32;
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                // Simple sound-wave glyph: brighter vertical bars over a dark disc.
                let on_wave =
                    (8..=11).contains(&x) || (14..=17).contains(&x) || (20..=23).contains(&x);
                let in_disc = {
                    let dx = (x as i32) - 16;
                    let dy = (y as i32) - 16;
                    dx * dx + dy * dy <= 15 * 15
                };
                let (pr, pg, pb) = if in_disc && on_wave {
                    (r, g, b)
                } else if in_disc {
                    (17, 20, 24)
                } else {
                    (0, 0, 0)
                };
                let alpha = if in_disc { 255 } else { 0 };
                rgba.extend_from_slice(&[pr, pg, pb, alpha]);
            }
        }
        Icon::from_rgba(rgba, size, size).ok()
    }
}

/// Windows notification-area tray icon + context menu controller (`CAP-005`).
pub struct SystemTrayMenu {
    tray: Option<TrayIcon>,
    status_item: Option<MenuItem>,
    bypass_item: Option<CheckMenuItem>,
    mute_item: Option<CheckMenuItem>,
    current_state: TrayVisualState,
}

impl SystemTrayMenu {
    /// Builds the tray icon and context menu; degrades to `None` tray on headless/no-shell hosts.
    pub fn new() -> Self {
        let menu = Menu::new();
        let open_item = MenuItem::with_id("open", "Open noiseX", true, None);
        let status_item = MenuItem::with_id("status", "Status: Stopped", false, None);
        let bypass_item =
            CheckMenuItem::with_id("bypass", "Bypass Noise Cancellation", true, false, None);
        let mute_item = CheckMenuItem::with_id("txmute", "Mute TX", true, false, None);
        let startstop_item = MenuItem::with_id("startstop", "Start / Stop Engine", true, None);
        let quit_item = MenuItem::with_id("quit", "Quit noiseX", true, None);

        let _ = menu.append(&open_item);
        let _ = menu.append(&status_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&bypass_item);
        let _ = menu.append(&mute_item);
        let _ = menu.append(&startstop_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(TrayVisualState::Stopped.tooltip())
            .with_icon_option()
            .build()
            .ok();

        Self {
            tray,
            status_item: Some(status_item),
            bypass_item: Some(bypass_item),
            mute_item: Some(mute_item),
            current_state: TrayVisualState::Stopped,
        }
    }

    /// Updates icon, tooltip, status text, and bypass checkmark when `state` changes.
    pub fn set_state(&mut self, state: TrayVisualState) {
        if state == self.current_state {
            return;
        }
        self.current_state = state;
        if let Some(tray) = &self.tray {
            let _ = tray.set_icon(state.icon());
            let _ = tray.set_tooltip(Some(state.tooltip()));
        }
        if let Some(item) = &self.status_item {
            item.set_text(state.status_text());
        }
        if let Some(item) = &self.bypass_item {
            item.set_checked(state == TrayVisualState::Bypassed);
        }
    }

    /// Syncs the `Mute TX` checkmark with engine mute state (`DR-010`).
    pub fn set_tx_muted(&self, muted: bool) {
        if let Some(item) = &self.mute_item {
            item.set_checked(muted);
        }
    }

    /// Returns current visual state.
    pub const fn state(&self) -> TrayVisualState {
        self.current_state
    }

    /// `true` if a native tray icon was successfully created on this host.
    pub const fn is_installed(&self) -> bool {
        self.tray.is_some()
    }

    /// Non-blocking poll of tray menu + icon click events; returns the first actionable event.
    pub fn poll_action(&self) -> TrayAction {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let action = match event.id().as_ref() {
                "open" => TrayAction::Open,
                "bypass" => TrayAction::ToggleBypass,
                "txmute" => TrayAction::ToggleTxMute,
                "startstop" => TrayAction::StartStop,
                "quit" => TrayAction::Quit,
                _ => TrayAction::None,
            };
            if action != TrayAction::None {
                return action;
            }
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    ..
                } | TrayIconEvent::DoubleClick { .. }
            ) {
                return TrayAction::Open;
            }
        }
        TrayAction::None
    }
}

impl Default for SystemTrayMenu {
    fn default() -> Self {
        Self::new()
    }
}

// `with_icon_option` helper on TrayIconBuilder in tray-icon 0.28.
trait TrayIconBuilderIconExt {
    fn with_icon_option(self) -> Self;
}

impl TrayIconBuilderIconExt for TrayIconBuilder {
    fn with_icon_option(mut self) -> Self {
        if let Some(icon) = TrayVisualState::Stopped.icon() {
            self = self.with_icon(icon);
        }
        self
    }
}
