---
task: TASK-021
session: gm-20261218-132000
completed_at: 2026-12-22T15:00:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-021
- **Files created:** `crates/noisex-core/tests/tx_mute_and_hotkey_config.rs`
- **Files modified (within scope):** `crates/noisex-core/src/config.rs`, `crates/noisex-core/src/lib.rs`, `crates/noisex-core/src/engine.rs`, `crates/noisex-core/src/pipeline.rs`, `crates/noisex-core/src/monitor.rs`, `crates/noisex-dsp/src/lib.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-021 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dr010_tx_mute_silences_tx_output_rx_unaffected`
  - `test_hotkey_config_defaults_sanitize_and_duplicate_chord_unbinds_mute`
  - `test_tx_mute_requires_live_tx_pipeline`
  - (tests-first commit `a71aba7` failed to compile: no `set_tx_mute`, no new config fields)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo test -p noisex-core --test tx_mute_and_hotkey_config` → exit 0 (`3 passed`)
  - `cargo test -p noisex-core -p noisex-dsp` → exit 0 (all suites green incl. FLOW-001..005, monitor, hotplug)
  - `cargo clippy -p noisex-core -p noisex-dsp --all-targets -- -D warnings` → exit 0
  - `bash .specs/tools/specs.sh scope TASK-021 main` → `scope OK`
- **Rules & invariants:**
  - `DR-010`: `AtomicDspParams::tx_mute` (wait-free, `DR-005`); TX pipeline worker zero-fills output frames and reports `-96 dBFS` output when muted, overriding bypass dry audio; RX chains read the same params but muting is gated by `apply_tx_mute && OutboundTx`, and the Mic Monitor tee pipeline passes `apply_tx_mute=false` so local audition is unaffected.
  - `CR-004` config: `launch_at_login=false`, `hotkey_bypass="Ctrl+Alt+B"`, `hotkey_tx_mute="Ctrl+Alt+M"` defaults; sanitizer trims, rejects unparseable/oversize (>64 B) to defaults, preserves empty as unbound, duplicate chord (case-insensitive) clears TX Mute; legacy TOML without keys loads defaults via struct-level `#[serde(default)]`.
  - `set_tx_mute` requires a live TX pipeline (`ERR_PIPELINE_NOT_RUNNING` otherwise); `start_engine` resets mute+bypass atomics.
- **Acceptance criteria:**
  - [x] TX Mute silences only TX (incl. while bypassed), RX unaffected; hotkey/login config round-trips with sanitization.
- **Assumptions & limitations:** Empty hotkey string = unbound (per `ui_contracts.md` Advanced Drawer wording); non-empty unparseable falls back to the field default per `database_schema.md`. OS hotkey registration and registry writes land in TASK-022.
- **Spec impact:** none
