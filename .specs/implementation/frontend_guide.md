---
tier: 4
role: frontend-implementation-guide
depends-on: contracts/ui_contracts.md · contracts/api_contracts.md · architecture/system_design.md
feeds-into: execution/tasks.md · implementation/testing_strategy.md
owner: AI-generated · human-approved
updated: 2026-12-18
---

# Desktop UI & System Tray Guide (`noisex-app`)

> AI instruction: Generate all `crates/noisex-app` code to match the patterns in this file. View structures must match `contracts/ui_contracts.md` and tokens must come from `contracts/design_system.md`. Never import audio driver internals (`cpal`) or duplicate `RoutingValidator` logic inside `noisex-app`—communicate exclusively through `noisex_core::EngineHandle`.

---

## Folder structure (`crates/noisex-app`)

```text
crates/noisex-app/
├── Cargo.toml
└── src/
    ├── main.rs                 # Win32 subsystem attr, single-instance guard (DR-008), tracing init, eframe launch
    ├── app.rs                  # MainCompactWindow (eframe::App impl, hidden-tray 0-repaint gating)
    ├── tray.rs                 # SystemTrayMenu (tray-icon builder, icon state renderer, menu event receiver)
    ├── theme.rs                # DesignTokens & apply_studio_dark_theme(&egui::Context)
    ├── strings.rs              # Centralized en-US UI labels, tooltips, and EngineErrorCode messages
    ├── single_instance.rs      # Safe wrapper / Local\ Win32 single-instance wakeup coordination
    └── panels/
        ├── mod.rs
        ├── header.rs           # HeaderStatusBar (Start/Stop, Bypass switch, Refresh, StatusBanner)
        ├── routing_card.rs     # PipelineRoutingCard (3-way mode + badged EndpointComboBox + Loop Guard UI)
        ├── dsp_card.rs         # DspControlsCard (Eco/Max selector + 0..100% Suppression Strength slider)
        ├── meters_strip.rs     # LiveMetersAndMonitorStrip (60 FPS ballistic LevelMeterBar + Test Mic)
        ├── advanced_drawer.rs  # AdvancedDrawerPanel (WASAPI/ASIO host, RX stereo, HPF, VAD Gate, buffer size)
        └── footer.rs           # DiagnosticsFooter (10 Hz latency ms, RTF %, drift ppm, XRuns)
```

---

## State management & Repaint gating (`NFR-005` Zero-GPU Hidden Tray Rule)

`egui` is immediate-mode: if you unconditionally call `ctx.request_repaint()`, it burns CPU/GPU even when minimized. Follow this exact visibility-gated repaint pattern:

```rust
impl eframe::App for MainCompactWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Drain tray menu events first (Open, Toggle Bypass, Start/Stop, Quit)
        self.handle_tray_events(ctx);

        // 2. Intercept window Close (X) -> hide to system tray instead of exiting (US-009)
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.window_visible = false;
            self.engine.notify_ui_visibility(false); // Enforces DR-004: forces Mic Monitor OFF immediately!
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            return;
        }

        // 3. When hidden in tray, DO NOT draw widgets and DO NOT schedule 60 Hz repaints (NFR-005 = 0% GPU)
        if !self.window_visible {
            return;
        }

        // 4. Read wait-free atomic telemetry snapshot & update smoothed ballistic meters
        self.telemetry = self.engine.read_telemetry_snapshot();
        self.update_ballistic_meters(ctx.input(|i| i.stable_dt));

        // 5. Render cards using DesignTokens
        egui::CentralPanel::default().show(ctx, |ui| {
            self.draw_contents(ui);
        });

        // 6. Request 60 Hz repaint ONLY when window is visible AND a pipeline or Mic Monitor is active
        if self.is_any_audio_active() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else {
            // Idle visible window: low-rate 2 Hz poll for external device hot-plug updates
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}
```

---

## Engine interaction rules

1. **Never block the UI frame (`16.6 ms` budget):**
   - Continuous sliders (`Suppression Strength`, `VAD Gate Threshold`) call `self.engine.set_suppression_strength(v)` directly on drag change (writes an atomic + queues a `500 ms` debounced config save in `EngineController`).
   - Stream lifecycle calls (`start_engine`, `stop_engine`, `set_pipeline_mode`, `set_pipeline_endpoints`) send non-blocking commands to `EngineController` so opening slow Windows audio drivers never freezes window dragging.
2. **Single source of truth for validation (`RoutingValidator`):**
   - Render loop-guard errors strictly from `self.telemetry.routing_validation` and `self.last_error_toast`. Never write ad-hoc string comparisons on device names inside `routing_card.rs`.

---

## Ballistic dB Meter Smoothing (`CR-002`)

Raw `10 ms` RMS jumps look jittery to human eyes. Apply asymmetric attack/release smoothing inside `meters_strip.rs`:
- **Attack (rising level):** Instant (`display_db = raw_db` when `raw_db > display_db`) so peaks are never hidden.
- **Release (falling level):** Exponential decay of `200 ms` (`60 dB/sec` falloff) down to `-96.0 dBFS`.
- Always render numeric readouts (`-18.4 dB`, `19.2 ms`, `0 XRuns`) using `egui::FontId::monospace(...)` (`DesignTokens::FONT_MONO`) so digits never shift neighboring labels horizontally.

---

## `SuppressionDial` widget pattern (`CR-006`)

Custom-painted `egui` widget (`panels/suppression_dial.rs`), no new dependency:

- Allocate a square rect (`ui.allocate_exact_size`), paint track + filled arc (sky → emerald per-vertex-color mesh) + knob with `ui.painter()`; centre Start/Stop is a real `egui::Button` overlaid in the same rect so focus/AccessKit semantics come free.
- Interaction must match the retired slider exactly: drag vertically or on the arc maps to `0.0..=1.0`; focused widget takes `ArrowUp/Right` `+1%`, `ArrowDown/Left` `−1%`, `Shift` multiplies by `5`; `response.on_hover_text` + `response.widget_info` expose the `%` value to AccessKit; disabled state mirrors `routing_validation != valid`.
- Every change calls `engine.set_suppression_strength(v)` only (atomic write in core — the widget itself stays allocation-free per frame beyond `egui`'s own shape allocation, and never runs when hidden to tray per `NFR-005`).
- Unit-test the pure value↔angle mapping as a free function (`studio_dark_evolved.rs`) — no painter access needed.

## Skeuomorphic widget pattern (`CR-008`)

Custom-painted widgets live in `panels/skeuo.rs` (`toggle_switch`, `transport_key`, `status_led`) plus the repainted `suppression_dial.rs`. Rules, from the reference's interaction correction:

- **Fixed chrome, moving rotor:** paint bezel/track/labels every frame; only the rotor indicator (and toggle knob) position changes with value. Never rotate labels or the whole widget.
- **Materials without CSS:** raised = mid-grey fill + 1px light top/left edge + 1px dark bottom/right edge; recessed = inverse + dark track fill. Soft shadows are a single offset rect painted *before* the widget rect (no blur). Keep shape counts bounded — these widgets repaint at meter rate only while visible (`NFR-005` still binds).
- **State is text:** toggle shows `ON`/`OFF` in its track, power shows Start/Stop, selected keys/cells show `ON` text — color/LED is redundant decoration on a dark bezel (`led_cyan` on `#252525`).
- **Semantics:** toggles/power use `WidgetInfo::selected` / `checkbox`-style infos; rotary keeps the `CR-006` slider `WidgetInfo` + arrow-key handling. Disabled widgets paint desaturated and ignore clicks.

## Loading, error, and empty states

| State | Pattern in `noisex-app` |
|-------|---------|
| `PipelineStatus::Starting` | Primary action button disabled with `"Starting…"` pill; sliders remain responsive |
| `RoutingValidation != Valid` | Conflicting `EndpointComboBox` outlined with `color.status_danger`, Start disabled, top `StatusBanner::Error` explains exact fix |
| `DegradedDeviceLost` | Amber `StatusBanner::Warning` (`"Audio device disconnected — waiting to auto-reconnect"`) + amber tray icon |
| First-run 0 Virtual Cables | Top `StatusBanner::Info` explaining VB-Cable setup while keeping `"Test Mic"` active |
| Corrupt `config.toml` recovered | Dismissible `StatusBanner::Warning` (`"Saved settings were corrupted and backed up to config.toml.bak"`) |
