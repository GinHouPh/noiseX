use std::path::Path;

use noisex_core::{EngineError, EngineErrorCode};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

/// Registry path for per-user login programs (`DR-011`: HKCU only, never HKLM).
const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Value name written under the Run key.
pub const LOGIN_VALUE_NAME: &str = "noiseX";

fn config_err(message: String) -> EngineError {
    EngineError::new(EngineErrorCode::ErrConfigCorrupt, message)
}

/// The exact Run value for `exe`: `"<exe>" --minimized`.
#[must_use]
pub fn login_launch_value(exe: &Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}

/// Returns the currently registered Run value, if any.
#[must_use]
pub fn registered_launch_value() -> Option<String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey_with_flags(RUN_KEY_PATH, KEY_READ).ok()?;
    key.get_value::<String, _>(LOGIN_VALUE_NAME).ok()
}

/// Returns `true` iff the Run value exactly matches `login_launch_value(exe)`.
#[must_use]
pub fn is_launch_at_login_registered(exe: &Path) -> bool {
    registered_launch_value().is_some_and(|v| v == login_launch_value(exe))
}

/// Registers or removes the HKCU Run login-launch value for `exe` (`DR-011`).
pub fn set_launch_at_login(enabled: bool, exe: &Path) -> Result<(), EngineError> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let (key, _disposition) = hkcu
            .create_subkey(RUN_KEY_PATH)
            .map_err(|e| config_err(format!("Could not open Windows startup registration: {e}")))?;
        key.set_value(LOGIN_VALUE_NAME, &login_launch_value(exe))
            .map_err(|e| config_err(format!("Could not register Windows startup launch: {e}")))
    } else {
        match hkcu.open_subkey_with_flags(RUN_KEY_PATH, KEY_WRITE) {
            Ok(key) => key.delete_value(LOGIN_VALUE_NAME).or_else(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    Ok(())
                } else {
                    Err(config_err(format!(
                        "Could not remove Windows startup registration: {e}"
                    )))
                }
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(config_err(format!(
                "Could not open Windows startup registration: {e}"
            ))),
        }
    }
}

/// Self-heals a missing/stale Run value when `launch_at_login` is enabled (`US-012`).
/// Returns `true` when the expected value is registered afterwards.
pub fn ensure_login_launch_registration(exe: &Path) -> bool {
    if is_launch_at_login_registered(exe) {
        return true;
    }
    set_launch_at_login(true, exe).is_ok() && is_launch_at_login_registered(exe)
}

/// Returns `true` when `--minimized` appears in the process arguments.
pub fn parse_minimized_arg<I: AsRef<str>>(args: &[I]) -> bool {
    args.iter().any(|a| a.as_ref() == "--minimized")
}
