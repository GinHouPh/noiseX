---
task: TASK-025
session: gm-20261218-132000
completed_at: 2026-12-23T09:30:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-025
- **Files created:** `crates/noisex-app/src/panels/suppression_dial.rs`, `crates/noisex-app/tests/studio_dark_evolved.rs`
- **Files modified (within scope):** `crates/noisex-app/src/theme.rs`, `crates/noisex-app/src/strings.rs`, `crates/noisex-app/src/app.rs`, `crates/noisex-app/src/panels/header.rs`, `crates/noisex-app/src/panels/dsp_card.rs`, `crates/noisex-app/src/panels/routing_card.rs`, `crates/noisex-app/src/panels/footer.rs`, `crates/noisex-app/src/panels/mod.rs`, `crates/noisex-app/tests/theme_accessibility.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-025 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dial_value_angle_mapping_roundtrip_0_100`
  - `test_dial_keyboard_steps_plus1_plus5`
  - `test_selected_card_state_is_text_not_color_only`
  - `test_hidden_tray_zero_repaints_preserved`
  - `test_cr006_evolved_tokens_meet_wcag_aa_contrast` (extended `theme_accessibility.rs`)
  - (tests-first commit `762f218` failed to compile: no dial module/functions, no Evolved tokens)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -j 2 --workspace --all-targets -- -D warnings` → exit 0
  - `cargo test -j 2 --workspace` → exit 0 (all suites green incl. studio_dark_evolved 4, theme 5)
  - `bash .specs/tools/specs.sh check --strict` → `0 failure(s), 0 warning(s)`
  - `bash .specs/tools/specs.sh scope TASK-025 main` → `scope OK`
- **Rules & invariants:**
  - `CR-006`: circular `SuppressionDial` (drag + Arrow keys ±1%/±5% Shift, dead-zone-clamped value↔angle pure functions unit-tested) replaces the slider with identical `set_suppression_strength` calls; centre button is the same Start/Stop semantics as the header (disabled identically when routing invalid); Eco/Max, Bypass, and PipelineMode render as labeled cards whose selected state is text (`ON`/`Bypass: On`) plus 2 px border, never color alone (`NFR-010`); gradient canvas/header accent are decorative strips with opaque card fills above them (no text on gradient); `NFR-005` hidden-tray zero-draw preserved by test.
  - No `EngineHandle` call changes, no tray/Advanced Drawer edits, no new dependency (`egui::Painter` only).
- **Acceptance criteria:**
  - [x] Dial drag/keyboard/centre Start-Stop preserve engine semantics; cards show selected state in text; hidden-tray zero repaint preserved.
  - [ ] Human-verified mockup walkthrough at 420×560 / 100–200% DPI — **pending human visual check** against `noisex-studio-dark-evolved-mockup.svg` (headless session cannot render-verify; layout is single-column with no fixed-width elements beyond the 104 px dial).
- **Assumptions & limitations:** Visual fidelity (gradient/card proportions vs mockup) requires a human walkthrough on a desktop session; all behavior/contrast/keyboard semantics are automated.
- **Spec impact:** none (implements CR-006 / baseline/v1.4)
