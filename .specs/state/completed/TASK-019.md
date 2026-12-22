---
task: TASK-019
session: gm-20261218-132000
completed_at: 2026-12-22T13:40:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-019
- **Files created:** `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs`, `crates/noisex-core/tests/e2e_flow004_hotplug_and_tray_lifecycle.rs`
- **Files modified (within scope):** none besides creations above
- **Files modified outside scope (documented deviation):** `crates/noisex-core/src/engine.rs`, `crates/noisex-core/src/routing.rs` — FLOW-001 test exposed a real defect: `set_mic_monitor` ran full-mode `RoutingValidator::validate`, so with 0 virtual cables installed (TX output unseeded) `"Test Mic"` failed `ERR_MISSING_DEVICE`, violating `contracts/user_flows.md` FLOW-001 failure branch ("still enabling Step 2 Test Mic"). Fix: new `RoutingValidator::validate_monitor_output` validates only the monitor topology (skips incomplete configured pairs, keeps DR-002 loopback + DR-003 ASIO checks for complete pairs, always includes TX-input source group); `set_mic_monitor` also no longer persists a rejected monitor override into config. Flagged by `specs.sh scope TASK-019`.
- **Tests seen failing first:**
  - `test_flow001_first_run_seeding_test_mic_tuning_and_hide_to_tray` (WF-004 seeding, Test Mic tee, Eco->Max + 90% strength, Bypass A/B, DR-004 60s auto-shutoff via `advance_clock`, window-close shutoff with TX still Running, `ERR_MONITOR_REQUIRES_VISIBLE_UI` while hidden)
  - `test_flow001_monitor_to_virtual_cable_blocked_and_no_cable_test_mic_still_works` (DR-002 `ERR_FEEDBACK_LOOP` for monitor->TX cable; 0-cable case: start blocked `ERR_MISSING_DEVICE` but Test Mic to headphones works)
  - `test_flow004_mid_call_disconnect_recovers_and_tray_bypass_quit_is_clean` (hidden-tray bidirectional; RX unplug -> `DegradedDeviceLost` with TX audio flowing DR-009; replug -> Running <=3s; tray Bypass both pipelines; Quit stops all + config flushed)
  - `test_flow004_quit_while_degraded_cancels_reconnect` (manual stop while degraded is permanent)
- **Commands run:**
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo test -p noisex-core` -> exit 0 (all suites green, incl. FLOW-001..004)
  - `cargo test --workspace` -> exit 0 (FLOW-001..FLOW-005 all pass workspace-wide)
  - `cargo clippy --workspace --all-targets -- -D warnings` -> exit 0
  - `bash .specs/tools/specs.sh check --strict` -> exit 0 (`0 failure(s), 0 warning(s)`)
  - `bash .specs/tools/specs.sh scope TASK-019 main` -> `OUT OF SCOPE: crates/noisex-core/src/engine.rs`, `crates/noisex-core/src/routing.rs` (documented deviation above)
- **Rules & invariants:**
  - `DR-004`: 60s + window-hide Mic Monitor auto-shutoff verified deterministically via `advance_clock`/`notify_ui_visibility(false)`; TX stream unaffected.
  - `DR-002`: monitor-to-virtual-cable blocked (`ERR_FEEDBACK_LOOP`) even with TX stopped, when TX pair is complete.
  - `DR-009`: RX device loss degrades only RX; TX keeps delivering processed audio; reconnect watcher restores RX <=3s; manual stop cancels reconnect.
  - No `src/**` behavior changed except the scoped monitor-validation fix; full-mode `RoutingValidator::validate` semantics unchanged.
- **Acceptance criteria:**
  - [x] All `FLOW-001`..`FLOW-005` E2E tests pass across the entire workspace.
- **Assumptions & limitations:** Tray-icon native events already covered by TASK-018 `tray_idle_and_mem`; FLOW-004 exercises tray semantics at the engine level (`set_bypass`/`stop_engine` while hidden) against `MockAudioBackend`.
- **Spec impact:** none (fix implements existing FLOW-001 failure branch)
