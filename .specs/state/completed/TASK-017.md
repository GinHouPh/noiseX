---
task: TASK-017
session: gm-20261218-132000
completed_at: 2026-12-22T12:52:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-017
- **Files created:** `crates/noisex-app/src/theme.rs`, `crates/noisex-app/src/strings.rs`, `crates/noisex-app/src/panels/mod.rs`, `header.rs`, `routing_card.rs`, `dsp_card.rs`, `meters_strip.rs`, `advanced_drawer.rs`, `footer.rs`, `crates/noisex-app/tests/theme_accessibility.rs`
- **Files modified (within scope):** none besides creations above
- **Files modified outside scope:** `crates/noisex-app/src/lib.rs` (3 module declarations `pub mod panels/strings/theme` — required wiring so in-scope modules are reachable; flagged by `specs.sh scope TASK-017`)
- **Tests seen failing first:**
  - `test_nfr010_theme_text_tokens_meet_wcag_aa_contrast`
  - `test_theme_application_to_egui_context_does_not_panic`
  - `test_strings_error_messages_cover_every_engine_error_code`
  - `test_endpoint_label_badges_virtual_cables`
  - (tests-first commit `be7e759` failed before theme/strings/panels existed)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -p noisex-app --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo test -p noisex-app` → exit 0 (`5 passed, 0 failed`)
  - `bash .specs/tools/specs.sh scope TASK-017 main` → `OUT OF SCOPE: crates/noisex-app/src/lib.rs` (documented deviation, see below)
- **Rules & invariants:**
  - `NFR-010`: WCAG contrast verified programmatically (text ≥ 4.5:1, status indicators ≥ 3.0:1); status always pairs color + text.
  - `design_system.md`: All colors/spacing/font sizes come from `DesignTokens`; no hardcoded widget colors.
  - egui 0.38 adaptations: `eframe::App::ui(root_ui)` root panel, `ComboBox::show_ui` `InnerResponse<Option<R>>`, `CollapsingResponse::body_returned`, `Context::set_style_of(Theme::Dark, Arc<Style>)`.
- **Acceptance criteria:**
  - [x] All 6 panels compile against frozen `EngineHandle` contract (header, routing, DSP, meters+Test Mic, advanced drawer, diagnostics footer) and pass accessibility/strings tests.
- **Assumptions & limitations:** Panels are wired into `MainCompactWindow` in TASK-018 (app.rs/main.rs are TASK-018 scope); Advanced host selectors are local state pending TASK-018 integration.
- **Spec impact:** none
