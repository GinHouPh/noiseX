---
task: TASK-004
session: gm-20261218-132000
completed_at: 2026-12-22T09:32:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-004
- **Files created:** `crates/noisex-core/tests/e2e_s000_smoke.rs`
- **Files modified (within scope):** none
- **Files modified outside scope:** NONE (`specs.sh scope TASK-004 main` → `scope OK`)
- **Tests seen failing first:** `e2e_s000_smoke` target did not exist prior to `TASK-004`; written directly against frozen `EngineController`, `load_config`, and `MockAudioBackend` contracts.
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo test -p noisex-core --test e2e_s000_smoke` → exit 0 (`2 passed, 0 failed`)
  - `cargo clippy --workspace --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `bash .specs/tools/specs.sh scope TASK-004 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `WF-004` & `NFR-009` verified by `e2e_s000_roundtrip_config_engine_and_mock_devices` (first-run device seeding + atomic persistence reload) and `e2e_s000_corrupt_config_creates_backup_and_restores_defaults` (`config.toml.bak` backup + `ErrConfigCorrupt`).
- **Acceptance criteria:**
  - [x] AC-1: Full round-trip (`load_config` → `EngineHandle` query/mutation → `MockAudioBackend` endpoint listing → `save_config` reload) passes headlessly in an isolated `TempDir`.
- **Assumptions & limitations:** none
- **Spec impact:** none
