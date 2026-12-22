---
tier: 3
role: user-flows-and-navigation
depends-on: domain/user_stories.md · domain/workflows.md · domain/capabilities.md
feeds-into: contracts/ui_contracts.md · implementation/testing_strategy.md (end-to-end tests)
owner: AI-generated in P4 · human-reviewed
sync-rule: If a flow changes, regenerate the affected pages in ui_contracts.md and the end-to-end test list.
updated: 2026-12-18
---

# User flows & navigation

> AI instruction: Each flow is a path a user takes to finish a task. Every Must story (`US-001`..`US-010`) maps to at least one flow below, and every flow maps to an integration / E2E test in `implementation/testing_strategy.md`. Screen and component names match `contracts/ui_contracts.md` exactly.

---

## Navigation map

| Area | Entry points | Child panels / surfaces | Visible to roles |
|---|---|---|---|
| Desktop Window (`MainCompactWindow`) | Launch `noiseX.exe`, left-click `SystemTrayMenu`, or `"Open noiseX"` tray item | `HeaderStatusBar`, `PipelineRoutingCard`, `DspControlsCard`, `LiveMetersAndMonitorStrip`, `DiagnosticsFooter`, collapsible `AdvancedDrawerPanel` | `Voice Call User`, `Power Audio User` |
| Background Tray (`SystemTrayMenu`) | Always present while `noiseX.exe` runs; primary surface after clicking window Close (`X`) | Context menu (`Open noiseX`, `Bypass Noise Cancellation`, `Start / Stop Engine`, `Quit noiseX`) | `Voice Call User`, `Power Audio User` |
| CLI (`noisex-cli.exe`) | PowerShell / cmd / CI runner | `devices`, `process`, `bench` subcommands | `Power Audio User` |

---

## Flows

### FLOW-001: First-Run Outbound Setup, Profile Tuning & `"Test Mic"` Self-Audition
Persona: `Maya (Voice Call User)`      Stories: `US-001`, `US-002`, `US-003`, `US-005`, `US-008`      Entry: `MainCompactWindow`
Preconditions: VB-Cable installed on Windows; `%APPDATA%\noiseX\config.toml` absent (first launch).

| Step | User action | System response | Next screen | Failure branch |
|---|---|---|---|---|
| 1 | Launch `noiseX.exe` | `WF-004` seeds `OutboundOnly`, auto-selects default USB Mic for TX Input and `CABLE Input [Virtual Cable]` for TX Output | `MainCompactWindow` (`stopped`) | If 0 virtual cables installed: displays non-blocking VB-Cable install hint while still enabling Step 2 `"Test Mic"` |
| 2 | Click `"Test Mic"` (`1` click from launch, `≤ 2` click budget `OBJ-005`) | `WF-002` opens mic + `Eco` DSP + headphone tee; `60 FPS` Input/Output/Noise-Removed meters animate; `60s` countdown starts | `LiveMetersAndMonitorStrip` (`MicMonitor: active`) | Headphone device busy → shows `ERR_MONITOR_OPEN_FAILED` banner without crashing |
| 3 | Switch Denoiser Profile `Eco` → `Max`, drag `Suppression Strength` to `90%`, toggle `Bypass` on/off to A/B listen | `DspChain` hot-swaps to `DeepFilterNet3` in `< 20 ms`; `CR-003` adjusts wet/dry; `5 ms` crossfade A/B compares noisy room vs clean voice | `DspControlsCard` | — |
| 4 | Click `"Start Engine"` (if not keeping TX live) and click window Close (`X`) | `DR-004` immediately turns `Mic Monitor` `off`; `OutboundTx` stays `running` into `CABLE Input`; window hides to tray (`0%` GPU `NFR-005`); `config.toml` saved | `SystemTrayMenu` (`Running`) | — |

**Success outcome:** Clean outbound voice streams continuously to `CABLE Output` (ready for Zoom/Teams/Discord), `Mic Monitor` is guaranteed `off`, and `noiseX` runs silently in the system tray.
**End-to-end test:** `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs`

---

### FLOW-002: Bidirectional Call Routing & Feedback Loop Guard Protection
Persona: `Maya / Alex`      Stories: `US-003`, `US-006`      Entry: `MainCompactWindow` → `PipelineRoutingCard`
Preconditions: `MainCompactWindow` open.

| Step | User action | System response | Next screen | Failure branch |
|---|---|---|---|---|
| 1 | Select `Bidirectional (Both)` in `PipelineRoutingCard` when TX Output = `CABLE Input` and RX Input = `CABLE Output` (same single VB-Cable) | `RoutingValidator` returns `invalid_single_cable_bidirectional` (`DR-001`); `"Start Engine"` disables and `StatusBanner` explains two separate virtual cables are required | `PipelineRoutingCard` (inline error state) | User clicks Start anyway → blocked pre-flight; existing `OutboundOnly` stream (if running) stays untouched |
| 2 | Change RX Input to `CABLE-B Output [Virtual Cable]` and RX Output to `Headphones` | `RoutingValidator` returns `valid`; error banner clears; `"Start Engine"` enables | `PipelineRoutingCard` (`valid`) | — |
| 3 | Click `"Start Engine"` | Both `OutboundTx` and `InboundRx` spawn independent MMCSS workers and transition `starting → running` | `MainCompactWindow` (`TX: Running`, `RX: Running`) | Exclusive-mode device conflict → `ERR_ENDPOINT_OPEN_FAILED` |

**Success outcome:** Both outbound mic and inbound call audio are denoised concurrently across independent clock domains with zero feedback loop risk.
**End-to-end test:** `crates/noisex-core/tests/e2e_flow002_bidirectional_and_loop_guard.rs`

---

### FLOW-003: Pro-Audio ASIO + Dual-Stereo Spatial RX Tuning
Persona: `Alex (Power Audio User)`      Stories: `US-002`, `US-004`, `US-005`, `US-006`      Entry: `MainCompactWindow` → `AdvancedDrawerPanel`
Preconditions: Compiled with `--features asio` (or tested against `MockAudioBackend` ASIO fixtures).

| Step | User action | System response | Next screen | Failure branch |
|---|---|---|---|---|
| 1 | Expand `AdvancedDrawerPanel` | Drawer opens smoothly; `ui_advanced_open = true` queued for `config.toml` | `AdvancedDrawerPanel` | — |
| 2 | Switch TX Input host to `ASIO` (XLR Channel 0) while keeping TX Output on `WASAPI` (`CABLE-A Input`) | `RoutingValidator` verifies `≤ 1` ASIO driver (`DR-003` `valid`) | `AdvancedDrawerPanel` | Selecting a *second* distinct ASIO driver on RX → `invalid_multiple_asio_drivers` (`DR-003`) |
| 3 | Switch `RX Channel Mode` to `Dual-Channel Stereo`, verify `80 Hz` HPF and `-48 dBFS` VAD Gate, inspect `DiagnosticsFooter` | `InboundRx` runs 2 independent channel `DspChain` instances preserving `> 30 dB` L/R panning separation; footer displays `Latency ≤ 35 ms`, `XRuns: 0` | `MainCompactWindow` | Mono output hardware → auto-downmixes safely without panic (`US-004` Negative AC) |

**Success outcome:** ASIO XLR microphone feeds WASAPI Virtual Audio Cable while spatial stereo Discord voice chat retains left/right speaker positioning.
**End-to-end test:** `crates/noisex-core/tests/e2e_flow003_asio_hybrid_and_dual_stereo.rs`

---

### FLOW-004: Mid-Call USB Disconnect Recovery & System Tray Control
Persona: `Maya (Voice Call User)`      Stories: `US-007`, `US-009`      Entry: `SystemTrayMenu` (window hidden during active call)
Preconditions: `Bidirectional` running while minimized to tray.

| Step | User action | System response | Next screen | Failure branch |
|---|---|---|---|---|
| 1 | USB RX headset accidentally unplugs mid-call | Within `≤ 250 ms`, `InboundRx` enters `degraded_device_lost`; tray icon shows amber warning badge; `OutboundTx` mic continues streaming `0` XRuns (`DR-009`) | `SystemTrayMenu` (`DegradedDeviceLost`) | — |
| 2 | User plugs USB headset back in `10 s` later | `2 s` reconnect watcher detects device and restores `InboundRx` to `running` within `≤ 3.0 s`; tray icon returns to emerald `Running` | `SystemTrayMenu` (`Running`) | Device stays unplugged `> 5 min` → `InboundRx` transitions cleanly to `stopped` |
| 3 | User right-clicks tray icon → clicks `Bypass Noise Cancellation` off/on, or clicks `Quit noiseX` at end of workday | Bypass crossfades in `5 ms`; on `Quit`, all streams stop, MMCSS handles revert, `config.toml` flushes, process exits `0` in `< 1 s` | Clean exit | — |

**Success outcome:** Mid-call hardware hiccups self-heal without dropping outbound call speech or requiring manual app restart.
**End-to-end test:** `crates/noisex-core/tests/e2e_flow004_hotplug_and_tray_lifecycle.rs`

---

### FLOW-005: Offline CLI Device Audit, WAV Denoising & CI Budget Benchmark
Persona: `Alex (Power Audio User)`      Stories: `US-010`      Entry: `noisex-cli.exe`
Preconditions: Reference noisy speech `.wav` fixture present.

| Step | User action | System response | Next screen | Failure branch |
|---|---|---|---|---|
| 1 | Run `noisex-cli devices` | Prints table of `Wasapi`/`Asio` endpoints with `(Virtual Cable)` markers, exits `0` | Terminal stdout | — |
| 2 | Run `noisex-cli process -i noisy.wav -o clean.wav --profile max --strength 1.0` | Writes `clean.wav` with `≥ 18 dB` noise floor attenuation, `0` NaNs, prints summary metrics, exits `0` | Terminal stdout | Missing/corrupt file → prints `ERR_CLI_IO` / `ERR_INVALID_WAV` on `stderr`, exits `2` |
| 3 | Run `noisex-cli bench --profile both --assert-budgets` | Measures `Eco` (`RTF ≤ 0.05`, `latency ≤ 25 ms`) and `Max` (`RTF ≤ 0.20`, `latency ≤ 35 ms`), exits `0` | Terminal stdout | Threshold breached → prints violated NFR budget, exits `1` |

**Success outcome:** Deterministic headless verification of DSP quality and performance budgets in local dev and CI.
**End-to-end test:** `crates/noisex-cli/tests/e2e_flow005_cli_commands.rs`

---

### FLOW-006: Global Hotkeys, TX Mute & Login Auto-Launch (R2)
Persona: `Maya (Voice Call User)`      Stories: `US-011`, `US-012`      Entry: `MainCompactWindow` Advanced Drawer / `--minimized` login launch
Preconditions: Milestone M1 (`v1.0.0`) installed; Bidirectional or OutboundOnly running for the hotkey steps.

| Step | User action | System response | Next screen | Failure branch |
|---|---|---|---|---|
| 1 | Press Bypass hotkey (`Ctrl+Alt+B` default) mid-call in Discord | Bypass crossfades `5 ms` without leaving the call app; tray icon flips to `Bypassed` | Call app (unchanged) / `SystemTrayMenu` (`Bypassed`) | Hotkey already registered by another app → non-blocking `StatusBanner`, previous binding kept (`US-011` Negative) |
| 2 | Press TX Mute hotkey (`Ctrl+Alt+M` default) | TX output renders silence to the virtual cable; RX callers' audio unaffected (`DR-010`); press again to unmute | Call app (unchanged) / `SystemTrayMenu` (`Muted` tooltip) | TX stopped → `ERR_PIPELINE_NOT_RUNNING` toast, no state change |
| 3 | Enable **Start with Windows** in Advanced Drawer, reboot/logon | `HKCU\...\Run` launches `noiseX --minimized`: window hidden in tray (`0%` GPU), configured pipelines auto-start iff `auto_start_pipelines = true` (`DR-011`) | `SystemTrayMenu` (hidden) | Registry denied → mapped error guidance, setting stays off (`US-012` Negative) |

**Success outcome:** Mid-call mute/bypass without focus switches, and a silent tray-only start at login with the user's last pipeline mode restored.
**End-to-end test:** `crates/noisex-core/tests/e2e_flow006_hotkeys_and_login_launch.rs` (engine/config half) + `crates/noisex-app/tests/hotkeys_and_autostart.rs` (registration/registry-glue half)

---

## First-run and onboarding

On a clean Windows install (`config.toml` absent):
1. `noiseX` opens `MainCompactWindow` (`420×560` px) in `< 800 ms` (`NFR-012`), pre-populating the user's default microphone and first detected Virtual Audio Cable (`WF-004`).
2. A single prominent `"Test Mic"` button in `LiveMetersAndMonitorStrip` lets the user hear their own denoised voice in `1` click (`≤ 2` click target `OBJ-005`) before touching Zoom, Teams, or Discord settings.

## Global states

| State | Behavior |
|---|---|
| Empty (0 Virtual Audio Cables installed) | Shows friendly VB-Cable setup banner; keeps `"Test Mic"` local audition fully functional |
| Loading (`PipelineStatus::starting`) | Disables Start button briefly (`< 150 ms`) with `"Starting…"` status badge; never blocks UI frame loop |
| Error (recoverable: loop guard / device busy / corrupt config) | Displays inline `StatusBanner` with exact `EngineErrorCode` guidance + `Retry` / `Dismiss` |
| Device disconnected (`degraded_device_lost`) | Amber badge + auto-reconnect spinner (`2 s` interval up to `5 min`); sibling pipeline unaffected |
| Hidden in System Tray | `egui` viewport invisible (`0` repaints/sec, `0%` GPU), `Mic Monitor` forced `off` (`DR-004`), audio workers stay live |
| Second instance launched | Signals running instance to unhide & focus `MainCompactWindow`, then exits `0` (`DR-008`) |
