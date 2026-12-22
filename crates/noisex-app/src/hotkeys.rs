use std::str::FromStr;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use noisex_core::{EngineError, EngineErrorCode};

/// Semantic action fired by a registered global hotkey (`US-011`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    ToggleBypass,
    ToggleTxMute,
}

fn binding_err(message: String) -> EngineError {
    EngineError::new(EngineErrorCode::ErrConfigCorrupt, message)
}

fn parse_chord(chord: &str) -> Result<Option<HotKey>, EngineError> {
    let trimmed = chord.trim();
    if trimmed.is_empty() {
        return Ok(None); // unbound
    }
    HotKey::from_str(trimmed)
        .map(Some)
        .map_err(|e| binding_err(format!("Invalid hotkey \"{trimmed}\": {e}")))
}

/// Owns OS-global hotkey registration for Bypass / TX Mute (`US-011`).
/// Registration failures are non-blocking: previous bindings stay active.
#[derive(Default)]
pub struct HotkeyController {
    manager: Option<GlobalHotKeyManager>,
    bypass_hotkey: Option<HotKey>,
    mute_hotkey: Option<HotKey>,
    bypass_chord: String,
    mute_chord: String,
}

impl std::fmt::Debug for HotkeyController {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HotkeyController")
            .field("manager_installed", &self.manager.is_some())
            .field("bypass_chord", &self.bypass_chord)
            .field("mute_chord", &self.mute_chord)
            .finish()
    }
}

impl HotkeyController {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Current effective bindings `(bypass, tx_mute)`; empty string = unbound.
    pub fn bindings(&self) -> (&str, &str) {
        (&self.bypass_chord, &self.mute_chord)
    }

    fn ensure_manager(&mut self) -> Result<&GlobalHotKeyManager, EngineError> {
        if self.manager.is_none() {
            self.manager = Some(GlobalHotKeyManager::new().map_err(|e| {
                EngineError::new(
                    EngineErrorCode::ErrEndpointOpenFailed,
                    format!("Could not start global hotkeys: {e}"),
                )
            })?);
        }
        Ok(self.manager.as_ref().expect("manager just ensured"))
    }

    /// Atomically (best-effort) replaces bindings: parse/duplicate errors and OS
    /// registration failures leave the previous bindings untouched.
    pub fn apply_bindings(&mut self, bypass: &str, mute: &str) -> Result<(), EngineError> {
        let new_bypass = parse_chord(bypass)?;
        let new_mute = parse_chord(mute)?;
        if let (Some(b), Some(m)) = (new_bypass, new_mute) {
            if b.id == m.id {
                return Err(binding_err(format!(
                    "Hotkey \"{}\" is already used for Bypass; TX Mute was not rebound.",
                    mute.trim()
                )));
            }
        }
        if new_bypass.is_none() && new_mute.is_none() {
            self.unregister_all();
            self.bypass_hotkey = None;
            self.mute_hotkey = None;
            self.bypass_chord = String::new();
            self.mute_chord = String::new();
            return Ok(());
        }

        let (old_bypass, old_mute) = (self.bypass_hotkey, self.mute_hotkey);
        let manager = self.ensure_manager()?;
        if let Some(old) = old_bypass {
            let _ = manager.unregister(old);
        }
        if let Some(old) = old_mute {
            let _ = manager.unregister(old);
        }
        let mut registered: Vec<HotKey> = Vec::new();
        let mut failure: Option<EngineError> = None;
        for hk in [new_bypass, new_mute].into_iter().flatten() {
            match manager.register(hk) {
                Ok(()) => registered.push(hk),
                Err(e) => {
                    failure = Some(EngineError::new(
                        EngineErrorCode::ErrEndpointOpenFailed,
                        format!("Hotkey is already registered by another app: {e}"),
                    ));
                    break;
                }
            }
        }
        if let Some(err) = failure {
            // Roll back: drop partial new registrations, restore previous bindings.
            for hk in registered {
                let _ = manager.unregister(hk);
            }
            if let Some(old) = old_bypass {
                let _ = manager.register(old);
            }
            if let Some(old) = old_mute {
                let _ = manager.register(old);
            }
            return Err(err);
        }

        self.bypass_hotkey = new_bypass;
        self.mute_hotkey = new_mute;
        self.bypass_chord = bypass.trim().to_string();
        self.mute_chord = mute.trim().to_string();
        Ok(())
    }

    fn unregister_all(&mut self) {
        if let Some(manager) = &self.manager {
            if let Some(hk) = self.bypass_hotkey {
                let _ = manager.unregister(hk);
            }
            if let Some(hk) = self.mute_hotkey {
                let _ = manager.unregister(hk);
            }
        }
    }

    /// Non-blocking drain of OS hotkey events; returns the first actionable Pressed event.
    pub fn poll_action(&self) -> Option<HotkeyAction> {
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state() != HotKeyState::Pressed {
                continue;
            }
            if self.bypass_hotkey.is_some_and(|hk| hk.id == event.id()) {
                return Some(HotkeyAction::ToggleBypass);
            }
            if self.mute_hotkey.is_some_and(|hk| hk.id == event.id()) {
                return Some(HotkeyAction::ToggleTxMute);
            }
        }
        None
    }
}

impl Drop for HotkeyController {
    fn drop(&mut self) {
        self.unregister_all();
    }
}
