---
tier: 3
role: frontend-component-contracts
depends-on: contracts/api_contracts.md · domain/user_stories.md · architecture/data_model.md
feeds-into: implementation/frontend_guide.md · implementation/testing_strategy.md
owner: AI-generated from api_contracts.md — never edited directly
sync-rule: Regenerate when api_contracts.md changes.
updated: 2026-12-18
---

# UI contracts (`eframe` / `egui` + `tray-icon`)

> AI instruction: Every view and widget here maps to a user story in `domain/user_stories.md` and calls only `EngineHandle` operations defined in `contracts/api_contracts.md`. Do not invent fields outside `architecture/data_model.md`. Because `noisex-app` is a single-window native `eframe` desktop app (`420×560` logical px, collapsible to tray), "routes" map to deterministic viewport & drawer panels.

---

## View & surface map

| Surface / Panel | Component struct | Auth required | User stories |
|-------|-----------|--------------|------------|
| Primary Window (`viewport: visible`) | `MainCompactWindow` | `LocalSession` (no login) | `US-001`..`US-009` |
| ↳ Top Bar & Status Banner | `HeaderStatusBar` | `LocalSession` | `US-003`, `US-006`, `US-007`, `US-009` |
| ↳ Pipeline Mode & Endpoint Routing | `PipelineRoutingCard` | `LocalSession` | `US-003`, `US-005`, `US-006` |
| ↳ Neural Profile & Strength Controls | `DspControlsCard` | `LocalSession` | `US-001`, `US-002` |
| ↳ Live Meters & `"Test Mic"` Strip | `LiveMetersAndMonitorStrip` | `LocalSession` | `US-008` |
| ↳ Collapsible Advanced Drawer | `AdvancedDrawerPanel` | `LocalSession` (`Power Audio User`) | `US-002`, `US-004`, `US-005` |
| ↳ Live Diagnostics Footer | `DiagnosticsFooter` | `LocalSession` | `US-008` |
| Windows Notification Area (Tray) | `SystemTrayMenu` | `LocalSession` | `US-002`, `US-007`, `US-009` |

---

## Primary Views & Panels

### `MainCompactWindow`
**Surface:** Root `eframe::App` viewport (`420×560` logical px default, min `380×500`, resizable height when Advanced Drawer expands)
**User stories:** `US-001`..`US-009`
**Engine calls:** `read_telemetry_snapshot()`, `current_config()`, `notify_ui_visibility(bool)`

**State (`UiAppState`):**
- `engine`: `EngineHandle` — non-blocking handle to `noisex-core`
- `endpoints`: `Vec<AudioEndpointInfo>` — cached discovered devices
- `config_draft`: `AppConfig` — local UI mirror synced with `engine.current_config()`
- `telemetry`: `EngineTelemetrySnapshot` — refreshed per visible frame (`60 Hz` meters, `10 Hz` numeric stats)
- `window_visible`: `bool` — when `CloseRequested` fires, intercepts close, calls `engine.notify_ui_visibility(false)` (`DR-004` shuts off `Mic Monitor`), sends `egui::ViewportCommand::Visible(false)`, and stops requesting repaints (`0%` GPU `NFR-005`)
- `last_error_toast`: `Option<EngineError>` — dismissible actionable error banner

**Loading state:** Non-blocking `"Starting audio pipelines…"` status pill while `PipelineStatus == starting`.
**Error state:** High-contrast inline banner at top showing exact user-facing message from `EngineErrorCode` + `"Retry"` or `"Refresh Devices"` button.
**Empty state (First run without Virtual Audio Cable):** Info banner `"No Virtual Audio Cable detected — install VB-Cable to route clean audio into Zoom/Teams/Discord. You can still test noise suppression right now using Test Mic."`

---

### `HeaderStatusBar`
**Surface:** Top strip inside `MainCompactWindow`
**User stories:** `US-002`, `US-003`, `US-007`, `US-009`
**Engine calls:** `start_engine()`, `stop_engine()`, `set_bypass(bool)`, `refresh_endpoints()`

**Props:**
- `tx_status`: `PipelineStatus`
- `rx_status`: `PipelineStatus`
- `routing_validation`: `RoutingValidation`
- `warning_banner`: `Option<&str>`

**Controls & Events:**
- Gradient header band (`CR-006`, decorative `#242B35` → `#111418`; no text sits on the gradient) with status dot **plus** text pill (`Running` / `Bypassed` / `Stopped`) — the dot never stands alone (`NFR-010`)
- Primary Start/Stop Engine button (disabled when `routing_validation != valid`) → calls `start_engine()` or `stop_engine()`
- Bypass Switch (`Active` / `Bypassed`, always pairs color + text label per `NFR-010`) → calls `set_bypass(bool)`
- Refresh Devices icon button (`⟳`) → calls `refresh_endpoints()`

---

### `PipelineRoutingCard`
**Surface:** Card 1 inside `MainCompactWindow`
**User stories:** `US-003`, `US-005`, `US-006`
**Engine calls:** `set_pipeline_mode(PipelineMode)`, `set_pipeline_endpoints(PipelineId, PipelineEndpointConfig)`

**Props:**
- `mode`: `PipelineMode` (`OutboundOnly` | `InboundOnly` | `Bidirectional`)
- `outbound_tx`: `&PipelineEndpointConfig`
- `inbound_rx`: `&PipelineEndpointConfig`
- `endpoints`: `&[AudioEndpointInfo]`
- `validation`: `RoutingValidation`

**Controls & Behavior:**
- 3-segment `PipelineMode` radio bar: `Outbound (Mic)` · `Inbound (Callers)` · `Bidirectional (Both)` — rendered as labeled `ModeCard`s per `CR-006` (selected = `2 px` border + `ON`/mode text, never color alone); same `set_pipeline_mode` call and keyboard order as the radio bar
- When `OutboundOnly` or `Bidirectional`: renders `TX Input (Mic)` dropdown + `TX Output (Virtual Cable)` dropdown.
- When `InboundOnly` or `Bidirectional`: renders `RX Input (Virtual Cable)` dropdown + `RX Output (Headphones)` dropdown.
- Every dropdown item displays `display_name`, sample rate (`48 kHz`), and a `[Virtual Cable]` badge pill when `is_virtual_cable == true`.
- **Inline Loop Guard (`US-006`):** Immediately highlights conflicting dropdowns in amber/red with the exact `DR-001`/`DR-002`/`DR-003` explanation when `validation != valid`.

---

### `DspControlsCard`
**Surface:** Card 2 inside `MainCompactWindow`
**User stories:** `US-001`, `US-002`
**Engine calls:** `set_denoiser_profile(DenoiserProfile)`, `set_suppression_strength(f32)`

**Props:**
- `profile`: `DenoiserProfile` (`Eco` | `Max`)
- `suppression_strength`: `f32` (`0.0..=1.0`, displayed as `0%..100%`)

**Controls & Behavior:**
- 2-segment `DenoiserProfile` selector:
  - `Eco (Low CPU · 10ms)` — tooltip: `"RNNoise pure-Rust engine (<2% CPU, great for fans & steady noise)"`
  - `Max (Deep Isolation · 20ms)` — tooltip: `"DeepFilterNet3 pure-Rust engine (blocks mechanical keyboards, clatter & dogs)"`
- `Suppression Strength` circular dial (`SuppressionDial`, `CR-006`; replaces the horizontal slider): drag on the arc or keyboard arrows (`±1%`, `±5%` with `Shift`) over `0%..100%` → calls `set_suppression_strength(pct / 100.0)` live with zero allocations; the numeric `%` readout beside the dial is the text equivalent of the arc position; centre button is the same Start/Stop as `HeaderStatusBar` (disabled identically when `routing_validation != valid`). `CR-008` repaint: skeuomorphic rotor-only rotary (fixed dark bezel, silver rotor + indicator, red `PowerButton` centre with desaturated off-state) — interaction and mapping unchanged.

---

### `LiveMetersAndMonitorStrip`
**Surface:** Card 3 inside `MainCompactWindow`
**User stories:** `US-008`
**Engine calls:** `set_mic_monitor(bool, Option<EndpointRef>)`

**Props:**
- `tx_telemetry`: `&PipelineTelemetry`
- `rx_telemetry`: `&PipelineTelemetry`
- `monitor_status`: `MicMonitorStatus` (`off` | `active`)
- `monitor_remaining_secs`: `f32`

**Controls & Behavior:**
- Smooth `60 FPS` horizontal bar meters (`-96 dBFS` to `0 dBFS` scale with `-60, -36, -18, -6, 0 dB` ticks):
  - `Input Level (dBFS)`
  - `Clean Output Level (dBFS)`
  - `Noise Removed (dB)` (`attenuation_db` downward reduction bar)
- Top-level `"Test Mic"` (`"Hear Myself"`) toggle button (`≤ 2` clicks from app launch, `OBJ-005`):
  - When `active`, displays `"Stop Test (48s)"` countdown badge + warning caption `"Self-test active — auto-stops in 60s or when window closes"`.

---

### `AdvancedDrawerPanel`
**Surface:** Collapsible accordion inside `MainCompactWindow` (`ui_advanced_open`)
**User stories:** `US-002`, `US-004`, `US-005`
**Engine calls:** `set_advanced_dsp(DspConfig, RxChannelMode)`, `set_pipeline_endpoints(...)`

**Controls:**
- Per-endpoint `Audio Host Backend` selector (`WASAPI` default | `ASIO` disabled cleanly with tooltip if unavailable per `US-005` Negative AC) + ASIO channel index picker + preferred buffer size (`128`, `192`, `240`, `480`, `960` frames).
- `RX Channel Mode` selector: `Mono Centered (Low CPU)` | `Dual-Channel Stereo (Spatial Calls)`.
- `80 Hz Rumble High-Pass Filter` checkbox + cutoff slider (`60–120 Hz`).
- `VAD Voice Gate` checkbox + threshold slider (`-70` to `-20 dBFS`).
- `Soft Limiter Ceiling` slider (`-6.0` to `-0.1 dBFS`, default `-0.5 dBFS` per `DR-007`).
- `Mic Monitor Output Device` dropdown (physical playback devices only; Virtual Audio Cables badged/blocked if looping per `DR-002`).
- `Keyboard Shortcuts` group (`US-011`): rebindable text fields for Bypass (`hotkey_bypass`, default `Ctrl+Alt+B`) and TX Mute (`hotkey_tx_mute`, default `Ctrl+Alt+M`); empty = unbound; duplicate/invalid chords rejected inline and never persisted.
- `Start with Windows` checkbox (`US-012`, `DR-011`): opt-in `HKCU\...\Run` login launch (`--minimized`); toggling writes/removes the Run value immediately and persists `launch_at_login`.

---

### `DiagnosticsFooter`
**Surface:** Bottom compact strip inside `MainCompactWindow` (`10 Hz` refresh)
**User stories:** `US-008`
**Props:** `&EngineTelemetrySnapshot`
**Displays:** `Latency: 18.4 ms` · `DSP Load: 3.2% RTF` · `Clock Drift: +14 ppm` · `XRuns: 0` · `48 kHz`.

---

### `SystemTrayMenu` (`tray-icon`)
**Surface:** Windows Notification Area icon + right-click Win32 context menu
**User stories:** `US-002`, `US-007`, `US-009`
**Engine calls:** `set_bypass(bool)`, `start_engine()`, `stop_engine()`, `notify_ui_visibility(true)`

**Tray Icon States (distinct shape + badge color for accessibility `NFR-010`):**
- `Running`: Solid emerald wave icon — tooltip `"noiseX — Active (Outbound / Bidirectional)"`
- `Bypassed`: Outlined wave-pause icon — tooltip `"noiseX — Bypassed"`
- `DegradedDeviceLost` / `Error`: Amber warning triangle overlay — tooltip `"noiseX — Audio Device Disconnected"`
- `Stopped`: Neutral slate icon — tooltip `"noiseX — Stopped"`

**Context Menu Items:**
1. `Open noiseX` (also triggered on left-click) → restores viewport (`Visible(true)`, `Focus`)
2. `Status: <Mode / State>` (disabled header label)
3. `Bypass Noise Cancellation` (checkable toggle ↔ `Bypass Mode`)
4. `Start / Stop Engine`
5. *(separator)*
6. `Quit noiseX` → stops streams, flushes `config.toml`, exits `0` (`US-009`)

---

## Rust UI Data Type Reference

All UI view-models import canonical Rust types directly from `noisex_core` (zero duplicate shadow structs):

```rust
pub use noisex_audio::{AudioEndpointInfo, AudioHostKind, EndpointDirection};
pub use noisex_core::{
    AppConfig, DspConfig, EndpointRef, EngineError, EngineErrorCode,
    EngineTelemetrySnapshot, MicMonitorStatus, PipelineEndpointConfig,
    PipelineId, PipelineMode, PipelineStatus, PipelineTelemetry, RoutingValidation,
    RxChannelMode,
};
pub use noisex_dsp::DenoiserProfile;
```
