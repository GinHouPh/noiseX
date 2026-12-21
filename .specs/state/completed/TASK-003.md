---
task: TASK-003
session: gm-20261218-132000
completed_at: 2026-12-22T09:28:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-003
- **Files created:** `crates/noisex-audio/src/backend.rs`, `crates/noisex-audio/src/mmcss.rs`, `crates/noisex-audio/src/mock.rs`, `crates/noisex-core/src/config.rs`, `crates/noisex-core/src/engine.rs`, `crates/noisex-core/src/error.rs`, `crates/noisex-core/src/routing.rs`, `crates/noisex-core/src/telemetry.rs`, `crates/noisex-app/src/app.rs`
- **Files modified (within scope):** `crates/noisex-dsp/src/lib.rs`, `crates/noisex-audio/src/lib.rs`, `crates/noisex-core/src/lib.rs`, `crates/noisex-cli/src/main.rs`, `crates/noisex-app/src/lib.rs`, `crates/noisex-app/src/main.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-003 main` → `scope OK`)
- **Tests seen failing first:**
  - `noisex_core::tests::test_app_config_default_toml_roundtrip`
  - `noisex_core::tests::test_engine_controller_list_endpoints_via_mock_backend`
  - (commit `99f2ce2` failed before `AppConfig`, `MockAudioBackend`, and `EngineController` were implemented)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy --workspace --all-targets -- -D warnings` → exit 0 (0 warnings; MSRV 1.87 verified)
  - `cargo test --workspace` → exit 0 (`7 passed, 0 failed`)
  - `bash .specs/tools/specs.sh scope TASK-003 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `ADR-002`, `ADR-005`: Exported canonical frozen types across `noisex-dsp`, `noisex-audio`, `noisex-core`, `noisex-cli`, and `noisex-app`.
  - `DR-001`..`DR-004`, `DR-007`, `NFR-009`: Implemented `AppConfig::sanitize_in_place`, atomic write-temp + rename `save_config`, `64 KB` bounded `load_config` with `.bak` corruption recovery, `RoutingValidator`, and `MainCompactWindow` (`eframe 0.38.1` `App::ui` visibility-gated repaint contract).
- **Acceptance criteria:**
  - [x] AC-1: All canonical public types in `contracts/api_contracts.md` and `contracts/ui_contracts.md` exist and pass TOML round-trip and mock endpoint enumeration tests.
- **Assumptions & limitations:** Adapted `eframe 0.38.1` `eframe::App::ui(&mut self, root_ui: &mut egui::Ui, frame: &mut eframe::Frame)` API (new in `eframe 0.38`).
- **Spec impact:** none
