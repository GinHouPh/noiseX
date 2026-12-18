---
tier: ops
role: operations-runbook
depends-on: implementation/infrastructure.md · architecture/security_model.md · domain/nfr.md
feeds-into: operations/release_plan.md · operations/handoff.md
owner: AI-drafted · human-reviewed
updated: 2026-12-18
---

# Operations & Troubleshooting Runbook (`noiseX`)

> AI instruction: Every procedure here uses exact commands from `implementation/infrastructure.md` so an operator or end user can diagnose, build, package, or recover `noiseX` without guesswork.

---

## System overview

| Component | Where it runs | Health check | Owner | Logs / Telemetry |
|---|---|---|---|---|
| `noiseX.exe` (`noisex-app`) | User's Windows 10/11 desktop session (GUI + Notification Tray) | Tray icon emerald `Running` + `DiagnosticsFooter` (`XRuns: 0`, `Latency ≤ 35 ms`) | Local User / Maintainer | `%LOCALAPPDATA%\noiseX\logs\noisex.log` |
| `noisex-cli.exe` (`noisex-cli`) | Local PowerShell / GitHub Actions CI | `noisex-cli devices` & `noisex-cli bench --profile both --assert-budgets` (exit `0`) | Developer / CI | `stdout` / `--json` |
| `config.toml` | `%APPDATA%\noiseX\config.toml` | Valid UTF-8 TOML (`schema_version = 1`) | `ConfigStore` (`noisex-core`) | Auto-backed up to `config.toml.bak` on corruption |

---

## Routine procedures

### 1. Build & Package Release Artifact
- **Trigger:** Milestone M1 complete and ready for Gate G4 UAT or release tag `vX.Y.Z`.
- **Prerequisites:** Windows 10/11 x64, Rust `1.87+` (`rustup`), MSVC C++ Build Tools; optional `CPAL_ASIO_DIR` pointing to Steinberg ASIO SDK if building with ASIO support.
- **Steps:**
  1. `bash .specs/tools/specs.sh check --strict`
  2. `cargo fmt --all -- --check`
  3. `cargo clippy --workspace --all-targets -- -D warnings`
  4. `cargo deny check advisories bans licenses sources`
  5. `cargo test --workspace`
  6. `cargo run --release -p noisex-cli -- bench --profile both --assert-budgets`
  7. `cargo build --workspace --release` (or `--features noisex-audio/asio` when `CPAL_ASIO_DIR` is set)
- **Verification:** Confirm `target\release\noisex-app.exe` (`noiseX.exe`) is `< 25 MB` and `pwsh -NoProfile -File scripts/demos/demo_s003.ps1` exits `0`.

### 2. Rollback to Previous Release
- **Trigger:** Audio glitch regression or crash discovered after updating `noiseX.exe`.
- **Steps:**
  1. Right-click `noiseX` tray icon → click `Quit noiseX`.
  2. Replace `noiseX.exe` / `noisex-cli.exe` with the previous release `.zip` binaries.
  3. If `config.toml` was modified incompatibly, delete or rename `%APPDATA%\noiseX\config.toml` (restores clean defaults in `< 50 ms`).
- **Expected duration:** `< 1 minute`.

### 3. Configuration Backup & Corrupt-File Recovery Rehearsal
- **Location:** `%APPDATA%\noiseX\config.toml`.
- **Rehearsal steps:**
  1. Quit `noiseX`.
  2. Write invalid bytes (`{{{corrupt`) into `%APPDATA%\noiseX\config.toml`.
  3. Launch `noiseX.exe`.
  4. Verify `noiseX` opens cleanly in `< 800 ms`, creates `%APPDATA%\noiseX\config.toml.bak`, and displays the settings-recovered banner.

### 4. Secrets & Certificates
- **Runtime secrets:** **None** (`0` API keys, tokens, or DB credentials exist).

### 5. Dependency & Security Updates
- **Cadence:** Monthly or immediately on RustSec advisory alert.
- **Process:** `cargo update` → `cargo deny check advisories bans licenses sources` → `cargo test --workspace` → `noisex-cli bench --profile both --assert-budgets`.

---

## Incidents & Common Troubleshooting

### Severity levels (Desktop Utility)

| Severity | Definition | Response target | Action |
|---|---|---|---|
| `SEV1` | Acoustic feedback loop escapes Loop Guard, crash on call start, or data/privacy violation (`DR-006`) | Immediate hotfix / yank release | Issue emergency patch; instruct users to quit tray app & select physical mic directly in call app |
| `SEV2` | Continuous XRuns / crackling on supported Windows 10/11 WASAPI + VB-Cable setup | `< 48 hours` | Collect `noisex.log` + `noisex-cli devices --json` + `noisex-cli bench --json` |
| `SEV3` | Minor UI alignment, cosmetic meter glitch, or non-standard virtual cable missing `[Virtual Cable]` badge | Next minor release | Log in `state/known_issues.md` |

### Common problems (troubleshooting matrix)

| Symptom | Likely cause | Fix | Verify |
|---|---|---|---|
| Call participants hear raw noisy mic instead of `noiseX` | Zoom / Teams / Discord Microphone is still set to physical mic instead of `CABLE Output (VB-Audio Virtual Cable)` | In `noiseX`, set `TX Output = CABLE Input` and click `Start Engine`; in Zoom/Teams/Discord, set Microphone = `CABLE Output` | Speak while tapping keyboard; check `Noise Removed (dB)` meter in `noiseX` |
| `"Bidirectional mode requires two separate virtual cables"` error (`ERR_SINGLE_CABLE_BIDIRECTIONAL`) | Only 1 free VB-Cable is installed, so TX Output and RX Input point to the same cable | Install a second virtual cable (e.g., VB-Audio Cable A+B or VAC) and assign `CABLE-A` to TX Output and `CABLE-B` to RX Input | `RoutingValidation` turns `valid` and `Start Engine` enables |
| `"Could not open audio device"` (`ERR_ENDPOINT_OPEN_FAILED`) | Another app (DAW, ASIO4ALL, or exclusive-mode media player) holds an Exclusive WASAPI lock on the mic/cable | Uncheck *"Allow applications to take exclusive control of this device"* in Windows Sound Properties (`mmsys.cpl`), or close the exclusive DAW | Click `Retry` / `Start Engine` |
| Occasional crackles (`XRuns > 0`) on an older laptop in `Max` + `DualStereo` mode | Old 2-core CPU saturating under 3 concurrent `DeepFilterNet3` channels (`dsp_rtf > 0.75`) | Switch Denoiser Profile from `Max` to `Eco` (`< 2%` CPU), or switch RX Channel Mode to `MonoCentered`, or raise preferred buffer from `192` to `480` frames in Advanced Drawer | `DiagnosticsFooter` shows `DSP Load < 25% RTF` and `XRuns` stops incrementing |
| `noiseX` sample rate mismatch or muffled VB-Cable audio | Windows Sound Control Panel configured VB-Cable internal format to `16-bit 11025 Hz` | Open `mmsys.cpl` → `CABLE Input` & `CABLE Output` → Advanced → set Default Format to `2 channel, 24-bit, 48000 Hz` | `DiagnosticsFooter` displays `48 kHz` |

## Local diagnostic alerts (in-app `DiagnosticsFooter` & banners)

| Alert condition | Threshold | Automatic / User Action |
|---|---|---|
| High DSP CPU saturation | `dsp_rtf > 0.80` sustained for `3 s` | Displays warning banner suggesting switching `Max` → `Eco` or `DualStereo` → `MonoCentered` |
| Device unplugged mid-call | `AUDCLNT_E_DEVICE_INVALIDATED` | Pipeline enters `degraded_device_lost`, tray turns amber, auto-polls every `2 s` for `5 min` (`WF-001`) |
| `Mic Monitor` left active | `60 s` elapsed or window closed to tray | Automatically shuts `Mic Monitor` `off` (`DR-004`) |
