---
task: TASK-013
session: gm-20261218-132000
completed_at: 2026-12-22T11:58:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-013
- **Files created:** `crates/noisex-core/src/pipeline.rs`, `crates/noisex-core/src/telemetry.rs` (`LivePipelineTelemetry`), `crates/noisex-core/tests/routing_validator.rs`, `crates/noisex-core/tests/config_persistence.rs`
- **Files modified (within scope):** `crates/noisex-core/src/engine.rs`, `crates/noisex-core/src/routing.rs`, `crates/noisex-core/src/lib.rs`, `crates/noisex-core/src/telemetry.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-013 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dr001_blocks_single_cable_bidirectional`, `test_dr002_blocks_self_and_monitor_loopback`, `test_dr003_blocks_two_distinct_asio_drivers` (written against TASK-003 skeleton validator; DR-002 monitor-into-TX-cable case exposed a real validator gap fixed in this task)
  - `test_pipeline_tx_and_rx_mono_end_to_end` (real MMCSS workers did not exist before this task)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -p noisex-core --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo test -p noisex-core` → exit 0 (`13 passed, 0 failed`)
  - `bash .specs/tools/specs.sh scope TASK-013 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-001`: Single-cable bidirectional rejected with `ERR_SINGLE_CABLE_BIDIRECTIONAL`.
  - `DR-002`: Self-loopback and Mic Monitor into TX-output/RX-input cable groups rejected with `ERR_FEEDBACK_LOOP` (validator extended to treat TX output cable as captured-by-call-app).
  - `DR-003`: Two distinct ASIO drivers rejected; ASIO+WASAPI hybrid allowed.
  - `WF-001`/`WF-003`: `AudioPipeline` MMCSS workers (`MmcssGuard` "Pro Audio") with `rtrb` SPSC rings + `rubato` PI resamplers + `DspChain`; mode downgrade stops only the removed pipeline; endpoint hot-switch restarts only the affected pipeline.
  - `CR-001`/`CR-005`: MonoCentered RX duplicates mono to L/R; live `estimated_latency_ms` computed per CR-005 into wait-free telemetry atomics.
- **Acceptance criteria:**
  - [x] `US-003` (3-way modes start real pipelines), `US-004` (MonoCentered path), `US-006` (loop guards), `US-009` (atomic `ConfigStore` round-trip, 64 KB cap, `DR-007` NaN/out-of-range sanitization).
- **Assumptions & limitations:** Mic Monitor audio tee and hot-plug auto-reconnect supervisor land in TASK-014.
- **Spec impact:** none
