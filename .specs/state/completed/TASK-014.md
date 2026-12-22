---
task: TASK-014
session: gm-20261218-132000
completed_at: 2026-12-22T12:14:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-014
- **Files created:** `crates/noisex-core/src/monitor.rs`, `crates/noisex-core/tests/hotplug_recovery.rs`, `crates/noisex-core/tests/privacy_fs_guard.rs`
- **Files modified (within scope):** `crates/noisex-core/src/engine.rs`, `crates/noisex-core/src/lib.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-014 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dr004_mic_monitor_tees_audio_and_autostops` (no monitor tee pipeline existed)
  - `test_hotplug_reconnect_restores_running_within_3s_and_manual_stop_cancels` (no reconnect supervisor)
  - (tests-first commit `164a462`; `test_dr009_rx_fault_does_not_interrupt_tx` already passed via stream-error callback)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo test -p noisex-core` → exit 0 (`17 passed, 0 failed`)
  - `cargo clippy -p noisex-core --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `bash .specs/tools/specs.sh scope TASK-014 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-004` & `WF-002`: `MicMonitorController` tee pipeline (TX input -> physical playback) with 60s deterministic timeout and window-hide auto-shutoff; enabling while hidden rejected with `ERR_MONITOR_REQUIRES_VISIBLE_UI`.
  - `DR-009`, `WF-001`, `NFR-008`: Stream-error callbacks transition affected pipeline to `degraded_device_lost` (≤ polling interval) without interrupting sibling; supervisor in `read_telemetry_snapshot` retries restart ≤ every 500 ms once endpoints reappear, gives up after 5 min, and manual `Stop` permanently cancels reconnect.
  - `DR-006` & `NFR-007`: Filesystem sandbox test proves engine writes only `config.toml` — zero `.wav`/PCM files during live streaming.
- **Acceptance criteria:**
  - [x] `US-007` (mid-call disconnect ≤ poll-detect + auto-resume ≤ 3s, manual-stop edge), `US-008` (≤2-click Mic Monitor tee + auto-stop + hidden-reject), `DR-006` privacy guard.
- **Assumptions & limitations:** Supervisor tick is driven by `read_telemetry_snapshot` (GUI polls 2–60 Hz), throttled to 500 ms/attempt; monitor uses a dedicated duplicate capture pipeline sharing wait-free DSP atomics.
- **Spec impact:** none
