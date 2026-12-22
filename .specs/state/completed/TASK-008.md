---
task: TASK-008
session: gm-20261218-132000
completed_at: 2026-12-22T11:18:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-008
- **Files created:** `crates/noisex-cli/src/processor.rs`, `tests/fixtures/noisy_speech_48k_mono.wav`, `tests/fixtures/noisy_speech_44k1_stereo.wav`, `tests/fixtures/empty_0frames.wav`
- **Files modified (within scope):** `crates/noisex-cli/src/main.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-008 main` → `scope OK`)
- **Tests seen failing first:**
  - `tests::test_process_wav_48k_and_44k1_and_error_cases` (commit `693794e` failed before `processor.rs` existed)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -p noisex-cli --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo test -p noisex-cli` → exit 0 (`3 passed, 0 failed`)
  - `cargo run --release -p noisex-cli -- bench --profile both --assert-budgets` → exit 0 (`Eco` RTF `0.0413 <= 0.05` / latency `23.0 <= 25.0 ms`; `Max` RTF `0.0475 <= 0.20` / latency `33.0 <= 35.0 ms`)
  - `bash .specs/tools/specs.sh scope TASK-008 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-006` & `DR-007`: Streaming `4096`-frame WAV I/O capped at `1 GB`, `--input != --output` collision guard, `0`-frame WAV division-by-zero protection, finite float clamping.
  - `NFR-001`, `NFR-003`, `NFR-004`: Verified `>= 18.0 dB` noise floor attenuation and release RTF/latency budgets.
- **Acceptance criteria:**
  - [x] `US-010`: `devices`, `process`, and `bench` subcommands match `contracts/api_contracts.md` exit codes (`0`, `1`, `2`) and JSON schemas, with deterministic synthetic WAV fixtures committed under `tests/fixtures/`.
- **Assumptions & limitations:** none
- **Spec impact:** none
