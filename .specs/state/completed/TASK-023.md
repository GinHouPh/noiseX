---
task: TASK-023
session: gm-20261218-132000
completed_at: 2026-12-23T08:20:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-023
- **Files created:** `crates/noisex-core/tests/e2e_flow006_hotkeys_and_login_launch.rs`
- **Files modified (within scope):** none besides creation above
- **Files modified outside scope:** NONE (`specs.sh scope TASK-023 main` → `scope OK`)
- **Tests seen failing first:** integration tests written against the TASK-021/022 implementation (tests-first commit `f15b1cf`); both passed on first run against integrated `TASK-021`+`TASK-022` code, confirming the cross-layer contract rather than driving new `src/**` changes:
  - `test_flow006_hotkey_mute_bypass_and_minimized_login_resume`
  - `test_flow006_duplicate_and_invalid_hotkey_bindings_sanitize_deterministically`
- **Commands run:**
  - `cargo test -j 2 -p noisex-core --test e2e_flow006_hotkeys_and_login_launch` → exit 0 (`2 passed`)
  - `cargo test -j 2 --workspace` → exit 0 (every suite `ok`, FLOW-001..FLOW-006 green)
  - `cargo clippy -j 2 --workspace --all-targets -- -D warnings` → exit 0
  - `bash .specs/tools/specs.sh check --strict` → exit 0 (`0 failure(s), 0 warning(s)`)
  - `bash .specs/tools/specs.sh scope TASK-023 main` → `scope OK`
- **Rules & invariants:**
  - `FLOW-006`: persisted minimized-login config (launch_at_login + auto_start_pipelines + custom hotkeys + Bidirectional) resumes identically after stop/respawn; hotkey-equivalent Bypass+TX Mute keeps RX audio flowing while TX renders silence (`DR-010`).
  - Sanitization is deterministic through the public `set_startup_preferences` seam: invalid → default, duplicate → mute unbound, oversize → default, empty preserved unbound; sanitized values are what lands in `config.toml`.
- **Acceptance criteria:**
  - [x] FLOW-001..FLOW-006 all pass workspace-wide.
- **Assumptions & limitations:** OS key-press delivery and real HKCU writes are covered by TASK-022 app tests; this task proves engine/config-level transitions only.
- **Spec impact:** none
