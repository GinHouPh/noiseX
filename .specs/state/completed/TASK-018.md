---
task: TASK-018
session: gm-20261218-132000
completed_at: 2026-12-22T13:10:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-018
- **Files created:** `crates/noisex-app/src/tray.rs`, `crates/noisex-app/src/single_instance.rs`, `crates/noisex-app/tests/tray_idle_and_mem.rs`
- **Files modified (within scope):** `crates/noisex-app/src/app.rs`, `crates/noisex-app/src/lib.rs`, `crates/noisex-app/src/main.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-018 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dr008_second_instance_guard_rejects_and_wakeup_signals_first`
  - `test_nfr005_hidden_window_tick_polls_without_drawing`
  - `test_nfr012_cold_window_construction_under_800ms`
  - (tests-first commit `bf9ef72` failed before tray/single-instance/app wiring existed)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo test -p noisex-app` → exit 0 (`8 passed, 0 failed`)
  - `cargo clippy -p noisex-app --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo build --release -p noisex-app` → exit 0 (`noiseX.exe = 13.79 MB < 25 MB`, NFR-012)
  - `bash .specs/tools/specs.sh scope TASK-018 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-008`: Safe-Rust file-lock `SingleInstanceGuard` (named Win32 mutex would require `unsafe`, forbidden in this crate); second launch writes wakeup signal and exits cleanly.
  - `NFR-005`: Hidden-to-tray `on_hidden_tick` polls tray/wakeup with zero widget draws (`draw_count` unchanged); 250 ms poll repaint while hidden, 16 ms active / 500 ms idle while visible.
  - `NFR-012`: Cold `MainCompactWindow` construction < 800 ms verified; release binary 13.79 MB.
  - `US-009`: Tray menu (`Open noiseX`, `Bypass Noise Cancellation`, `Start / Stop Engine`, `Quit noiseX`) with icon/tooltip/checkmark state sync from live telemetry; Studio Dark theme applied in `run_native` closure; real `CpalAudioBackend` selected unless `NOISEX_USE_MOCK_AUDIO=1`.
- **Acceptance criteria:**
  - [x] `SystemTrayMenu`, 0%-GPU hidden lifecycle, single-instance guard, and live `MainCompactWindow` with all 6 panels wired.
- **Assumptions & limitations:** Tray icon creation degrades gracefully to `None` on headless hosts; FLOW-001/FLOW-004 full-stack E2E lands in TASK-019.
- **Spec impact:** none
