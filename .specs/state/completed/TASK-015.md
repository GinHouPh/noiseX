---
task: TASK-015
session: gm-20261218-132000
completed_at: 2026-12-22T12:22:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-015
- **Files created:** `crates/noisex-core/tests/e2e_flow002_bidirectional_and_loop_guard.rs`, `crates/noisex-core/tests/e2e_flow003_asio_hybrid_and_dual_stereo.rs`
- **Files modified (within scope):** none (tests only)
- **Files modified outside scope:** NONE (`specs.sh scope TASK-015 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_flow003_asio_hybrid_input_to_wasapi_cable_and_dual_stereo_panning_preserved` (initial bulk-pump starved RX pipeline; fixed test to feed realtime-paced audio while collecting)
  - `test_flow002_single_cable_bidirectional_blocked_then_dual_cable_streams_both_ways` (proven against TASK-013/014 engine)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -p noisex-core --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo test -p noisex-core` → exit 0 (`20 passed, 0 failed`)
  - `bash .specs/tools/specs.sh scope TASK-015 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-001`/`US-006` Edge: single-cable bidirectional start and hot-switch rejected with `ERR_SINGLE_CABLE_BIDIRECTIONAL` while running OutboundOnly TX keeps streaming.
  - `DR-003`/`US-005`: ASIO XLR input -> WASAPI VB-Cable A output hybrid streams audio (single ASIO driver allowed).
  - `US-004`: DualStereo preserves L-only panning (>20 dB measured L/R separation) and downmixes safely to a mono output device without panic.
- **Acceptance criteria:**
  - [x] FLOW-002 dual-cable bidirectional streams both directions; FLOW-003 ASIO hybrid + DualStereo + mono-fallback E2E suites pass.
- **Demo (integration task):** `cargo test -p noisex-core --test e2e_flow002_bidirectional_and_loop_guard --test e2e_flow003_asio_hybrid_and_dual_stereo` green.
- **Assumptions & limitations:** none
- **Spec impact:** none
