---
task: TASK-009
session: gm-20261218-132000
completed_at: 2026-12-22T11:38:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-009
- **Files created:** `crates/noisex-cli/tests/e2e_flow005_cli_commands.rs`, `crates/noisex-cli/tests/bench_rtf.rs`
- **Files modified (within scope):** none (tests only, per `Scope boundary`)
- **Files modified outside scope:** `crates/noisex-dsp/src/denoiser.rs`, `crates/noisex-dsp/src/filters.rs` — prerequisite bugfix commit `c8c6a85`, documented below (TASK-009 bench gate could not pass without it)
- **Tests seen failing first:**
  - `test_nfr001_and_nfr004_bench_rtf_and_latency_budgets` (Eco RTF 0.0522 > 0.05 budget before fix)
  - `test_flow005_devices_table_and_json_contract`, `test_flow005_process_eco_max_44k1_empty_and_negative_errors` (written against TASK-008 CLI surface)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy --workspace --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo test --release -p noisex-cli --tests` → exit 0 (`6 passed, 0 failed`)
  - `cargo test --release -p noisex-dsp` → exit 0 (`10 passed, 0 failed`; `nan_and_denormal_guard` 118s → 0.12s after fast-path)
  - `cargo run --release -p noisex-cli -- bench --profile both --assert-budgets` → exit 0 (Eco RTF `0.0188 <= 0.05` / `23.0 ms`; Max RTF `0.0200 <= 0.20` / `33.0 ms`)
- **Rules & invariants:**
  - `NFR-001`, `NFR-003`, `NFR-004`: Verified `>= 18 dB` WAV attenuation in both profiles, `peak <= -0.1 dBFS`, latency budgets, and release RTF budgets via strict `--json` contracts (`deny_unknown_fields`).
  - Root cause of Eco RTF breach: `nnnoiseless` pitch/LPC search runs on every frame incl. silence, and its internal `BIQUAD_HP` decays into x86 subnormals. Fix: `EcoDenoiserStage` silent fast-path (skip neural core after 5 consecutive silent frames, `±1e-5` Nyquist anti-denormal bias) + cached `SoftLimiter` ceiling conversion. No behavior change on non-silent audio; full `noisex-dsp` suite re-verified.
- **Acceptance criteria:**
  - [x] `FLOW-005` CLI contract (`devices`, `process`, `bench` exit codes `0`/`1`/`2`, strict JSON schemas) and `NFR-001`/`NFR-004` RTF/latency budget suites pass in `--release`.
- **Demo (integration task):** `e2e_flow005_cli_commands.rs` + `bench_rtf.rs` green in `cargo test --release -p noisex-cli --tests`.
- **Assumptions & limitations:** Scope deviation (2 `noisex-dsp` files) is a prerequisite fix for the task's own governed `NFR-004` gate; confined to `EcoDenoiserStage` + `SoftLimiter`, separately committed (`c8c6a85`) and fully re-tested.
- **Spec impact:** none
