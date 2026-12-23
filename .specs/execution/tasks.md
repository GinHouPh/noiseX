---
tier: 5
role: canonical-task-definitions
depends-on: execution/milestones.md · domain/user_stories.md · architecture/module_map.md · all Tier 4 guides
feeds-into: execution/dependency_graph.md · coordination/task_board.md (derived) · state/traceability.md
owner: AI-generated in P6 · human-approved at Gate G3
updated: 2026-12-18
---

# Task definitions

> AI instruction: This file holds task **definitions only**. It never holds live status. Status is derived from git (see `coordination/protocol.md`):
> `done` = `state/completed/TASK-NNN.md` exists · `claimed` = branch `claim/TASK-NNN` exists · otherwise `todo` (or `blocked` if a dependency is not done).
> Never edit a definition after baseline except through `state/change_requests.md`. Never start a task whose dependencies are not `done`. Work only inside `Scope boundary`.

## Complexity
`XS` (< 1h) · `S` (1–3h) · `M` (3–6h) · `L` (6–12h) · `XL` must be decomposed. Estimates are active effort; record the ratio in `state/learning_log.md`.

---

## Slice S-000 — Walking skeleton (Milestone M0)

### TASK-001: Bootstrap 5-crate Rust 1.87+ workspace, pinned `Cargo.lock`, lint/license policies, and `AGENTS.md`
**Slice:** S-000   **Lane:** workspace-infra   **Complexity:** S
**Governs:** Foundation · `NFR-007` · `NFR-011` · `NFR-012` · `ADR-002` · `ADR-006`
**Objective:** Scaffold the 5-crate Cargo workspace (`noisex-dsp`, `noisex-audio`, `noisex-core`, `noisex-app`, `noisex-cli`) wiring all pinned `[workspace.dependencies]` across the 5 member manifests so `Cargo.lock` freezes cleanly upfront, alongside `#![forbid(unsafe_code)]` boundaries, `clippy.toml` network-type bans, `deny.toml` license checks, `AGENTS.md`, and `THIRD_PARTY_NOTICES.md`.
**Depends on:** —
**Required capabilities:** infrastructure, devops, rust
**Execution mode:** ai_executable
**Spec refs:** `architecture/system_design.md` · `architecture/module_map.md` · `implementation/coding_standards.md` · `implementation/infrastructure.md` · `architecture/security_model.md` · `foundation/research.md`
**Context pack:** Follow `implementation/infrastructure.md` §Workspace Manifests & Bootstrap Contract verbatim for `[workspace.dependencies]`, `clippy.toml`, `deny.toml`, and `AGENTS.md`. Link every workspace dependency in its owning member crate's `Cargo.toml` now so downstream tasks (`TASK-003`..`TASK-018`) never need to modify `Cargo.toml` or `Cargo.lock`. Confirm `rustup` (`1.87+`, `x86_64-pc-windows-msvc`) is active on the host before compiling (`SPK-002` caught `rubato 5.1.1` MSRV `1.87`).
**Scope boundary:**
  - INCLUDED: `Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.gitignore`, `AGENTS.md`, `THIRD_PARTY_NOTICES.md`, `crates/**`
  - EXCLUDED: `.specs/**`, `.github/**`
**Tests first:** One compiling crate-boundary unit test per crate verifying `#![forbid(unsafe_code)]` and workspace linkage.
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash .specs/tools/specs.sh check --strict`
**Done when:** Clean workspace builds and passes fmt, clippy, and unit tests with 0 warnings; `state/completed/TASK-001.md` written.
**Budget:** 2h active (`1.5–3h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** If `rustc`/`cargo` is absent on a fresh Windows dev host, install via `winget install Rustlang.Rustup` (`x86_64-pc-windows-msvc`) as documented in `implementation/infrastructure.md`.

---

### TASK-002: Add GitHub Actions Windows CI workflow enforcing all 7 quality and budget gates
**Slice:** S-000   **Lane:** workspace-infra   **Complexity:** S
**Governs:** `NFR-011` · `NFR-012`
**Objective:** Add `.github/workflows/ci.yml` on `windows-latest` executing `specs.sh check --strict`, `cargo fmt`, `cargo clippy -D warnings`, `cargo deny check`, `cargo test --workspace`, `cargo llvm-cov`, and release binary size/startup smoke checks.
**Depends on:** TASK-001
**Required capabilities:** infrastructure, devops
**Execution mode:** ai_executable
**Spec refs:** `implementation/infrastructure.md` · `architecture/security_model.md`
**Context pack:** Mirror the exact 7 stages and commands from `implementation/infrastructure.md` §Project commands and §CI/CD pipeline without inventing divergent commands.
**Scope boundary:**
  - INCLUDED: `.github/workflows/ci.yml`
  - EXCLUDED: `crates/**`, `.specs/**`
**Tests first:** Validate workflow YAML syntax and confirm `bash .specs/tools/specs.sh check --strict` runs cleanly from repo root.
**Verification target:** `bash .specs/tools/specs.sh check --strict && cargo clippy --workspace --all-targets -- -D warnings`
**Done when:** `.github/workflows/ci.yml` matches all 7 `infrastructure.md` CI gates; `state/completed/TASK-002.md` written.
**Budget:** 1h active (`1–1.5h`, `90%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Runs in parallel with `TASK-003` (disjoint paths).

---

### TASK-003: Implement skeleton vertical path across `AppConfig` TOML, `EngineController`, `MockAudioBackend`, CLI, and app stub
**Slice:** S-000   **Lane:** core-skeleton   **Complexity:** M
**Governs:** Foundation · `ADR-002` · `ADR-005`
**Objective:** Deliver the thinnest end-to-end data/API/UI round-trip: canonical `AppConfig` & contract types in `noisex-core`, in-memory `MockAudioBackend` in `noisex-audio`, non-blocking rolling `tracing` init, `noisex-cli devices` listing mock/OS endpoints, and minimal `noisex-app` window displaying loaded config state.
**Depends on:** TASK-001
**Required capabilities:** backend, frontend, rust
**Execution mode:** ai_executable
**Spec refs:** `architecture/data_model.md` · `contracts/database_schema.md` · `contracts/api_contracts.md` · `implementation/backend_guide.md` · `implementation/frontend_guide.md`
**Context pack:** Export exact contract types (`AppConfig`, `PipelineMode`, `DenoiserProfile`, `RxChannelMode`, `AudioEndpointInfo`, `EngineErrorCode`, `EngineHandle`, `EngineTelemetrySnapshot`) so downstream parallel lanes (`S-001` DSP, `S-002` Audio, `S-003` UI panels) compile against frozen signatures immediately!
**Scope boundary:**
  - INCLUDED: `crates/noisex-dsp/src/**`, `crates/noisex-audio/src/**`, `crates/noisex-core/src/**`, `crates/noisex-cli/src/**`, `crates/noisex-app/src/**`
  - EXCLUDED: `Cargo.toml` (root), `.github/**`, `.specs/**`
**Tests first:** Unit tests for `AppConfig::default()` TOML round-trip and `EngineController::list_endpoints()` via `MockAudioBackend`.
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
**Done when:** All canonical public types in `contracts/api_contracts.md` and `contracts/ui_contracts.md` exist and pass unit tests; `state/completed/TASK-003.md` written.
**Budget:** 3.5h active (`3–5h`, `80%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Freezing exact Rust struct/trait signatures here unlocks 3-way parallel execution after `TASK-005`.

---

### TASK-004: Integrate Slice `S-000` walking-skeleton end-to-end smoke test
**Slice:** S-000   **Lane:** noisex-core   **Complexity:** XS
**Governs:** Foundation · `NFR-009`
**Objective:** Prove a full round-trip (`load_config` → `EngineHandle` query/mutation → `MockAudioBackend` endpoint listing → `save_config` reload) in an end-to-end integration test.
**Depends on:** TASK-002, TASK-003
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `execution/milestones.md` · `contracts/api_contracts.md` · `implementation/testing_strategy.md`
**Context pack:** Use `tempfile::TempDir` for isolated `config.toml` verification; zero real audio hardware required.
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/tests/e2e_s000_smoke.rs`
  - EXCLUDED: `crates/*/src/**`, `.specs/**`
**Tests first:** Write `e2e_s000_roundtrip_config_engine_and_mock_devices` covering both valid round-trip and missing-file first-run bootstrap.
**Verification target:** `cargo test -p noisex-core --test e2e_s000_smoke && cargo clippy --workspace --all-targets -- -D warnings`
**Done when:** `e2e_s000_smoke` passes cleanly; `state/completed/TASK-004.md` written.
**Budget:** 1h active (`0.5–1.5h`, `90%` confidence)
**Review required:** no   **Risk:** low
**Notes:** Slice `S-000` integration task.

---

### TASK-005: Create and run Slice `S-000` walking-skeleton reproducible demo script
**Slice:** S-000   **Lane:** workspace-infra   **Complexity:** XS
**Governs:** Foundation · `NFR-012`
**Objective:** Provide and execute `scripts/demos/demo_s000.ps1` verifying clean spec checks, workspace build, tests, and `noisex-cli devices --json` execution to close Milestone M0.
**Depends on:** TASK-004
**Required capabilities:** devops, testing
**Execution mode:** ai_executable
**Spec refs:** `execution/milestones.md` · `implementation/infrastructure.md`
**Context pack:** Invoke only commands from `implementation/infrastructure.md` §Project commands.
**Scope boundary:**
  - INCLUDED: `scripts/demos/demo_s000.ps1`
  - EXCLUDED: `crates/**`, `.specs/**`
**Tests first:** Script exits non-zero if any sub-check (`specs.sh check --strict`, `cargo test`, `noisex-cli devices --json` valid JSON check) fails.
**Verification target:** `pwsh -NoProfile -File scripts/demos/demo_s000.ps1`
**Done when:** `demo_s000.ps1` exits `0` on integrated `main` and output is captured in `state/completed/TASK-005.md`.
**Budget:** 0.5h active (`0.5–1h`, `95%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Slice `S-000` demo task; completing `TASK-005` unlocks parallel Milestone M1 lanes (`noisex-dsp`, `noisex-audio`, `noisex-app`).

---

## Slice S-001 — Hybrid 48 kHz Voice DSP Chain & Offline WAV CLI (Milestone M1)

### TASK-006: Implement classical 48 kHz voice filters, `CR-001`/`CR-002` metrics, `DR-007` sanitizer, and `Eco` (`nnnoiseless`) denoiser
**Slice:** S-001   **Lane:** noisex-dsp   **Complexity:** M
**Governs:** `US-001` · `US-002` · `DR-005` · `DR-007` · `CR-001` · `CR-002` · `NFR-003` · `NFR-004`
**Objective:** Build the zero-allocation 48 kHz classical stages (`80 Hz` Butterworth HPF via `biquad`, VAD Noise Gate with `150 ms` hold + `80 ms` release, Soft Limiter `≤ -0.1 dBFS`, denormal/`NaN` sanitizer, `CR-001`/`CR-002` level math) and the `Eco` (`nnnoiseless 0.5.2`) `DenoiserStage`.
**Depends on:** TASK-005
**Required capabilities:** backend, rust, dsp
**Execution mode:** ai_executable
**Spec refs:** `architecture/data_model.md` · `domain/user_stories.md` · `domain/domain_rules.md` · `domain/nfr.md` · `implementation/backend_guide.md` · `implementation/testing_strategy.md`
**Context pack:** `nnnoiseless` operates on `[f32; 480]` (`10 ms` @ 48 kHz) scaled to 16-bit PCM amplitude (`[-32768.0, 32767.0]`)—remember to scale `f32 * 32767.0` on entry and `/ 32767.0` on exit! Enforce `#![forbid(unsafe_code)]` and zero heap allocations on `process_frame_48k` (`DR-005`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-dsp/**`
  - EXCLUDED: `crates/noisex-audio/**`, `crates/noisex-core/**`, `crates/noisex-app/**`, `crates/noisex-cli/**`, `.specs/**`
**Tests first:** `crates/noisex-dsp/tests/nan_and_denormal_guard.rs` (`DR-007` clamping, `NaN`/`Inf`/denormals, `30 Hz` HPF `≥ 15 dB` attenuation, gate `≥ 20 dB` attenuation, `CR-001`/`CR-002` silence floor `-96.0 dBFS`) and `Eco` SNR attenuation unit test.
**Verification target:** `cargo test -p noisex-dsp && cargo clippy -p noisex-dsp --all-targets -- -D warnings`
**Done when:** All classical DSP, `DR-007`, and `Eco` denoiser tests pass with 0 warnings; `state/completed/TASK-006.md` written.
**Budget:** 4h active (`3–5h`, `85%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Runs concurrently with `TASK-011` (`noisex-audio`) and `TASK-017` (`noisex-app`).

---

### TASK-007: Implement `Max` (`MaxDenoiserStage` Zero-Alloc Hybrid Deep-Filter) denoiser, `CR-003` `DspChain`, Bypass crossfade, and zero-alloc proof
**Slice:** S-001   **Lane:** noisex-dsp   **Complexity:** M
**Governs:** `US-001` · `US-002` · `DR-005` · `CR-003` · `NFR-001` · `NFR-003` · `NFR-004` · `NFR-006` · `T-004` · `ADR-008`
**Objective:** Record `SPK-001` benchmark outcome, implement the zero-allocation pure-Rust `MaxDenoiserStage` (`nnnoiseless` neural GRU + `realfft 3.5.1` 960-pt STFT + 32-band ERB + `10 ms` lookahead spectral-flux transient/keyboard suppressor + 96-bin 5-tap complex harmonic deep filter & post-filter, `ADR-008`), assemble `DspChain` with `CR-003` lookahead-aligned wet/dry blending and `5 ms` click-free Bypass crossfade, and prove `0` heap allocations over 10,000 frames (`NFR-006`).
**Depends on:** TASK-006
**Required capabilities:** backend, rust, dsp
**Execution mode:** ai_executable
**Spec refs:** `execution/spikes.md` · `state/decisions_log.md` · `domain/domain_rules.md` · `domain/nfr.md` · `architecture/security_model.md` · `implementation/backend_guide.md` · `implementation/testing_strategy.md`
**Context pack:** Per `ADR-008` (`CR-002`), pre-allocate all 960-pt Vorbis STFT/ISTFT overlap-add, `realfft` scratch, 32-band ERB, 1-frame (`480`-sample = `10 ms`) lookahead spectral buffer, and 96-bin 5-tap complex deep-filter buffers in `MaxDenoiserStage::new()`. Pre-warm both `Eco` (`480`-sample delay) and `Max` (`960`-sample = `20 ms` delay) inside `DspChain` so hot-switching takes `< 20 ms` with `0` allocations (`ISSUE-003`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-dsp/**`
  - EXCLUDED: `crates/noisex-audio/**`, `crates/noisex-core/**`, `crates/noisex-app/**`, `crates/noisex-cli/**`, `.specs/**`
**Tests first:** `crates/noisex-dsp/tests/realtime_no_alloc.rs` (`CountingAlloc` proving `0` allocations across 10,000 frames with profile switch, strength sweep, and Bypass crossfade `< -60 dBFS` step transient) and `crates/noisex-dsp/tests/snr_quality.rs` (`≥ 18.0 dB` noise floor attenuation and `peak ≤ -0.1 dBFS` for both `Eco` and `Max`).
**Verification target:** `cargo test --release -p noisex-dsp && cargo clippy -p noisex-dsp --all-targets -- -D warnings`
**Done when:** `SPK-001` result recorded, `realtime_no_alloc` and `snr_quality` pass in `--release`; `state/completed/TASK-007.md` written.
**Budget:** 5.5h active (`4–7h`, `75%` confidence)
**Review required:** yes   **Risk:** high
**Notes:** Closes `A-003` and mitigates `R-003`.

---

### TASK-008: Implement `noisex-cli` (`devices`, streaming `process`, `bench --assert-budgets`) and noisy-speech WAV fixtures
**Slice:** S-001   **Lane:** noisex-cli   **Complexity:** M
**Governs:** `US-010` · `DR-006` · `DR-007` · `NFR-001` · `NFR-003` · `NFR-004`
**Objective:** Implement all three `noisex-cli` subcommands matching `contracts/api_contracts.md` (`devices`, `4096`-frame streaming `process` with `--input != --output` guard, and `bench --assert-budgets` with human table & `--json` output) plus deterministic `16/44.1/48 kHz` noisy-speech WAV test fixtures.
**Depends on:** TASK-007
**Required capabilities:** backend, rust, testing
**Execution mode:** ai_executable
**Spec refs:** `contracts/api_contracts.md` · `domain/user_stories.md` · `architecture/security_model.md` · `implementation/testing_strategy.md`
**Context pack:** Print `(Virtual Cable)` marker in `noisex-cli devices` stdout (`US-010` AC1); handle `0`-frame empty WAVs without division-by-zero (`US-010` Edge); exit `2` on invalid args/I/O (`ERR_CLI_IO`, `ERR_INVALID_WAV`) and exit `1` on breached `--assert-budgets`.
**Scope boundary:**
  - INCLUDED: `crates/noisex-cli/src/**`, `tests/fixtures/**`
  - EXCLUDED: `Cargo.toml`, `Cargo.lock`, `crates/noisex-dsp/**`, `crates/noisex-app/**`, `.specs/**`
**Tests first:** Unit/CLI tests covering `44.1 kHz` & `48 kHz` WAV processing, `--input == --output` rejection, missing file exit `2`, corrupt WAV exit `2`, and `0`-length WAV handling.
**Verification target:** `cargo test -p noisex-cli && cargo run --release -p noisex-cli -- bench --profile both --assert-budgets`
**Done when:** `noisex-cli` passes all unit tests and `--release` budget assertions (`Eco` RTF `≤ 0.05` / latency `≤ 25 ms`; `Max` RTF `≤ 0.20` / latency `≤ 35 ms`); `state/completed/TASK-008.md` written.
**Budget:** 3.5h active (`3–5h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Synthetic fixtures must contain zero personal voice recordings (`testing_strategy.md`).

---

### TASK-009: Integrate Slice `S-001` CLI contract, SNR quality, and RTF budget E2E test suite (`FLOW-005`)
**Slice:** S-001   **Lane:** noisex-cli   **Complexity:** S
**Governs:** `US-001` · `US-002` · `US-010` · `NFR-001` · `NFR-003` · `NFR-004`
**Objective:** Write and pass the end-to-end `FLOW-005` CLI test suite (`e2e_flow005_cli_commands.rs` and `bench_rtf.rs`) verifying `devices --json`, `process --json` (`≥ 18.0 dB` attenuation, `0` NaNs, `peak ≤ -0.1 dBFS`), and `bench --assert-budgets` exit codes `0`, `1`, and `2`.
**Depends on:** TASK-008
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/user_flows.md` · `contracts/api_contracts.md` · `implementation/testing_strategy.md`
**Context pack:** Invoke compiled `noisex-cli` binary against `tests/fixtures/` and `tempfile::TempDir` outputs; deserialize `--json` stdout strictly against contract schemas.
**Scope boundary:**
  - INCLUDED: `crates/noisex-cli/tests/**`
  - EXCLUDED: `crates/*/src/**`, `.specs/**`
**Tests first:** `e2e_flow005_cli_commands.rs` (positive + negative corrupt/missing WAV + zero-frame edge) and `bench_rtf.rs`.
**Verification target:** `cargo test --release -p noisex-cli --tests && cargo clippy --workspace --all-targets -- -D warnings`
**Done when:** All `FLOW-005` and RTF/latency budget integration tests pass; `state/completed/TASK-009.md` written.
**Budget:** 2h active (`1.5–2.5h`, `90%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Slice `S-001` integration task.

---

### TASK-010: Create and run Slice `S-001` WAV denoising & RTF benchmark demo script
**Slice:** S-001   **Lane:** workspace-infra   **Complexity:** XS
**Governs:** `US-001` · `US-010` · `OBJ-001` · `OBJ-003` · `OBJ-004`
**Objective:** Author and execute `scripts/demos/demo_s001.ps1` producing A/B denoised WAV outputs (`Eco` & `Max`) in a temp output folder and printing verified SNR reduction, RTF, and pipeline latency metrics.
**Depends on:** TASK-009
**Required capabilities:** testing, devops
**Execution mode:** ai_executable
**Spec refs:** `execution/milestones.md` · `implementation/infrastructure.md`
**Context pack:** Clean up temporary output WAVs or write to `$env:TEMP\noisex_demo_s001` and print measured JSON report.
**Scope boundary:**
  - INCLUDED: `scripts/demos/demo_s001.ps1`
  - EXCLUDED: `crates/**`, `.specs/**`
**Tests first:** Script asserts exit code `0` on both `process` (`attenuation_db >= 18.0`) and `bench --assert-budgets`.
**Verification target:** `pwsh -NoProfile -File scripts/demos/demo_s001.ps1`
**Done when:** `demo_s001.ps1` passes and measured dB/RTF/latency numbers are logged in `state/completed/TASK-010.md`.
**Budget:** 0.5h active (`0.5–1h`, `95%` confidence)
**Review required:** no   **Risk:** low
**Notes:** Slice `S-001` demo task.

---

## Slice S-002 — Multi-Backend Audio Transport, PI Clock-Drift Engine & Dual-Pipeline Routing (Milestone M1)

### TASK-011: Implement `CpalAudioBackend` (`Wasapi` + optional `Asio`), Virtual Audio Cable detector, `MmcssGuard`, and `MockAudioBackend`
**Slice:** S-002   **Lane:** noisex-audio   **Complexity:** M
**Governs:** `US-003` · `US-005` · `T-005` · `ADR-004`
**Objective:** Implement `CpalAudioBackend` supporting `192`-frame (`4.0 ms`) low-latency WASAPI Shared streams (`SPK-002`) and `--features asio` (`SPK-003`), Virtual Audio Cable heuristic detection & `virtual_cable_group_key` normalization, RAII Win32 `MmcssGuard` (`"Pro Audio"`), and fault/skew-injectable `MockAudioBackend`.
**Depends on:** TASK-005
**Required capabilities:** backend, rust
**Execution mode:** ai_executable
**Spec refs:** `execution/spikes.md` · `architecture/system_design.md` · `architecture/data_model.md` · `contracts/api_contracts.md` · `implementation/backend_guide.md`
**Context pack:** Run `SPK-002` WASAPI period check and `SPK-003` non-ASIO default compile check. Normalize VB-Cable (`CABLE Input` / `CABLE Output`), VB-Cable A/B/C/D, Virtual Audio Cable (`Line 1`), and Voicemeeter (`VAIO` / `AUX`) into deterministic `virtual_cable_group_key` strings so `DR-001`/`DR-002` match paired capture/render sides reliably! Keep all `unsafe` Win32 code strictly inside `crates/noisex-audio/src/mmcss.rs`.
**Scope boundary:**
  - INCLUDED: `crates/noisex-audio/**`
  - EXCLUDED: `crates/noisex-dsp/**`, `crates/noisex-core/**`, `crates/noisex-app/**`, `.specs/**`
**Tests first:** `crates/noisex-audio/tests/virtual_cable_detection.rs` (testing VB-Cable, VB-Cable A+B, VAC, Voicemeeter, and physical USB mics/headsets, plus unavailable-ASIO graceful error `ERR_ASIO_UNAVAILABLE`).
**Verification target:** `cargo test -p noisex-audio && cargo clippy -p noisex-audio --all-targets -- -D warnings`
**Done when:** `CpalAudioBackend`, `MockAudioBackend`, `MmcssGuard`, and virtual-cable group matching pass all tests; `state/completed/TASK-011.md` written.
**Budget:** 4.5h active (`3.5–6h`, `80%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Runs in parallel with Slice `S-001` (`TASK-006`..`TASK-010`) and `TASK-017`!

---

### TASK-012: Implement wait-free `SpscAudioRing` (`rtrb`) and `AdaptiveResampler` (`rubato 5.1` + `CR-004` PI clock-drift controller)
**Slice:** S-002   **Lane:** noisex-audio   **Complexity:** M
**Governs:** `US-003` · `DR-005` · `CR-004` · `NFR-001` · `NFR-002` · `NFR-006`
**Objective:** Build the zero-allocation `rtrb 0.4.1` `SpscAudioRing` (with atomic XRun counting and startup pre-fill) and `AdaptiveResampler` (`rubato 5.1.1` converting `16/44.1/48/96 kHz` ↔ `48 kHz` with `CR-004` PI ratio adjustment holding `output_ring` within `±2.0 ms` of the `240`-frame `5.0 ms` target midpoint).
**Depends on:** TASK-011
**Required capabilities:** backend, rust, dsp
**Execution mode:** ai_executable
**Spec refs:** `domain/domain_rules.md` · `domain/nfr.md` · `domain/workflows.md` · `implementation/backend_guide.md` · `implementation/testing_strategy.md`
**Context pack:** Clamp PI ratio excursion to `±0.005` (`±5000 ppm`) with integral anti-windup per `CR-004`. Prove `0` heap allocations inside `AdaptiveResampler::process_chunk` and `SpscAudioRing` push/pop (`DR-005`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-audio/**`
  - EXCLUDED: `crates/noisex-dsp/**`, `crates/noisex-core/**`, `crates/noisex-app/**`, `.specs/**`
**Tests first:** `crates/noisex-audio/tests/drift_stability.rs` simulating `60` minutes of `+150 ppm` and `-150 ppm` clock skew across `44.1 kHz → 48 kHz` and `48 kHz → 48 kHz` streams (asserting `0` unrecovered XRuns, fill error `≤ ±2.0 ms`, and `0` heap allocations).
**Verification target:** `cargo test --release -p noisex-audio --test drift_stability && cargo clippy -p noisex-audio --all-targets -- -D warnings`
**Done when:** `drift_stability` passes `±150 ppm` 60-minute simulated soak with `0` XRuns; `state/completed/TASK-012.md` written.
**Budget:** 4.5h active (`3.5–6h`, `80%` confidence)
**Review required:** yes   **Risk:** high
**Notes:** Closes `A-004` and mitigates `R-001` & `R-007`.

---

### TASK-013: Implement `RoutingValidator` (`DR-001`..`DR-003`), atomic `ConfigStore` (`WF-004`), and 3-way `AudioPipeline` (`TX`/`RX`, `MonoCentered`/`DualStereo`)
**Slice:** S-002   **Lane:** noisex-core   **Complexity:** M
**Governs:** `US-003` · `US-004` · `US-006` · `US-009` · `DR-001` · `DR-002` · `DR-003` · `DR-007` · `DR-009` · `CR-001` · `CR-005` · `NFR-009`
**Objective:** Implement `RoutingValidator` (`Feedback Loop Guard` + multi-ASIO guard), atomic `500 ms`-debounced `ConfigStore` with `.bak` corruption recovery, and real-time `AudioPipeline` orchestration supporting `OutboundOnly`, `InboundOnly`, `Bidirectional`, and switchable `MonoCentered` / `DualStereo` RX processing.
**Depends on:** TASK-007, TASK-012
**Required capabilities:** backend, rust
**Execution mode:** ai_executable
**Spec refs:** `domain/domain_rules.md` · `domain/workflows.md` · `contracts/database_schema.md` · `contracts/api_contracts.md` · `implementation/backend_guide.md`
**Context pack:** Enforce `US-003` Edge case (downgrading `Bidirectional` → `OutboundOnly` stops RX cleanly without causing `1` XRun on TX) and `US-006` Edge case (rejecting invalid hot-switch keeps current valid pipeline running). Preserve `> 30 dB` L/R stereo separation in `DualStereo` RX (`US-004`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/src/**`, `crates/noisex-core/tests/routing_validator.rs`, `crates/noisex-core/tests/config_persistence.rs`
  - EXCLUDED: `Cargo.toml`, `Cargo.lock`, `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `crates/noisex-app/**`, `.specs/**`
**Tests first:** `routing_validator.rs` (`DR-001` single-cable bidirectional block, `DR-002` self-loop block, `DR-003` two-ASIO-driver block, ASIO+WASAPI hybrid allow) and `config_persistence.rs` (`64 KB` cap, `DR-007` `NaN`/out-of-range clamping, corrupt TOML → `config.toml.bak` recovery `< 50 ms`).
**Verification target:** `cargo test -p noisex-core && cargo clippy -p noisex-core --all-targets -- -D warnings`
**Done when:** All `RoutingValidator`, `ConfigStore`, and 3-way pipeline mode/stereo unit & integration tests pass; `state/completed/TASK-013.md` written.
**Budget:** 5h active (`4–6h`, `80%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Mitigates `R-002` and `R-004`.

---

### TASK-014: Implement `MicMonitorController` (`DR-004`), hot-plug `2 s` reconnect supervisor (`DR-009`), and privacy filesystem guard (`DR-006`)
**Slice:** S-002   **Lane:** noisex-core   **Complexity:** M
**Governs:** `US-007` · `US-008` · `DR-002` · `DR-004` · `DR-006` · `DR-009` · `NFR-007` · `NFR-008` · `T-001` · `T-002`
**Objective:** Complete `EngineController` resilience and safety: `MicMonitorController` with `DR-002` loop guard and deterministic `60 s` / window-hide auto-shutoff (`DR-004`), `≤ 250 ms` disconnect detection + `2 s` polling (`≤ 3.0 s` RTO) hot-plug recovery (`WF-001`, `DR-009`), and volatile-only filesystem privacy verification (`DR-006`).
**Depends on:** TASK-013
**Required capabilities:** backend, security, rust
**Execution mode:** ai_executable
**Spec refs:** `domain/workflows.md` · `domain/domain_rules.md` · `domain/nfr.md` · `architecture/security_model.md` · `contracts/api_contracts.md`
**Context pack:** Expose `advance_clock(Duration)` (or injectable monotonic clock) on `EngineController` so `60 s` `Mic Monitor` timeout and `2 s` / `5 min` reconnect tests run in milliseconds with zero sleep flakiness (`implementation/testing_strategy.md`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/src/**`, `crates/noisex-core/tests/hotplug_recovery.rs`, `crates/noisex-core/tests/privacy_fs_guard.rs`
  - EXCLUDED: `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `crates/noisex-app/**`, `.specs/**`
**Tests first:** `hotplug_recovery.rs` (`≤ 250 ms` transition to `degraded_device_lost`, sibling TX unaffected when RX unplugs `DR-009`, `≤ 3.0 s` auto-resume on replug, manual Stop cancels polling) and `privacy_fs_guard.rs` (verifying zero WAV/PCM files created in sandbox during streaming).
**Verification target:** `cargo test -p noisex-core && cargo clippy -p noisex-core --all-targets -- -D warnings`
**Done when:** `hotplug_recovery` and `privacy_fs_guard` pass deterministically; `state/completed/TASK-014.md` written.
**Budget:** 4h active (`3–5h`, `85%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Mitigates `R-005`.

---

### TASK-015: Integrate Slice `S-002` E2E bidirectional routing, ASIO hybrid, and stereo panning test suite (`FLOW-002`, `FLOW-003`)
**Slice:** S-002   **Lane:** noisex-core   **Complexity:** S
**Governs:** `US-003` · `US-004` · `US-005` · `US-006` · `US-007`
**Objective:** Prove `FLOW-002` (single-cable bidirectional rejection → dual-cable `CABLE-A`/`CABLE-B` bidirectional streaming) and `FLOW-003` (ASIO XLR input → WASAPI Virtual Cable output + `DualStereo` `> 30 dB` L/R panning preservation) end-to-end across `noisex-core`, `noisex-audio`, and `noisex-dsp`.
**Depends on:** TASK-014
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/user_flows.md` · `domain/user_stories.md` · `implementation/testing_strategy.md`
**Context pack:** Feed panned synthetic speech+noise through `MockAudioBackend` (`CABLE-A`, `CABLE-B`, mock `ASIO` interface) into real `EngineController` + `AdaptiveResampler` + `DspChain`.
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/tests/e2e_flow002_bidirectional_and_loop_guard.rs`, `crates/noisex-core/tests/e2e_flow003_asio_hybrid_and_dual_stereo.rs`
  - EXCLUDED: `crates/*/src/**`, `.specs/**`
**Tests first:** Full `FLOW-002` and `FLOW-003` E2E tests including negative single-cable, negative dual-ASIO, and mono-output fallback cases.
**Verification target:** `cargo test -p noisex-core --test e2e_flow002_bidirectional_and_loop_guard --test e2e_flow003_asio_hybrid_and_dual_stereo && cargo clippy --workspace --all-targets -- -D warnings`
**Done when:** Both E2E suites pass with 0 warnings; `state/completed/TASK-015.md` written.
**Budget:** 2.5h active (`2–3.5h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Slice `S-002` integration task.

---

### TASK-016: Create and run Slice `S-002` multi-backend routing & clock-drift demo script
**Slice:** S-002   **Lane:** workspace-infra   **Complexity:** XS
**Governs:** `US-003` · `US-005` · `US-006` · `OBJ-002` · `OBJ-005`
**Objective:** Author and execute `scripts/demos/demo_s002.ps1` demonstrating live Windows endpoint discovery, `Feedback Loop Guard` protection, `+150 ppm` zero-XRun drift stability, and hot-plug self-healing.
**Depends on:** TASK-015
**Required capabilities:** testing, devops
**Execution mode:** ai_executable
**Spec refs:** `execution/milestones.md` · `implementation/infrastructure.md`
**Context pack:** Run `noisex-cli devices` plus the `S-002` E2E and drift proofs with formatted summary output.
**Scope boundary:**
  - INCLUDED: `scripts/demos/demo_s002.ps1`
  - EXCLUDED: `crates/**`, `.specs/**`
**Tests first:** Script fails immediately (`$ErrorActionPreference = 'Stop'`) if any verification check exits non-zero.
**Verification target:** `pwsh -NoProfile -File scripts/demos/demo_s002.ps1`
**Done when:** `demo_s002.ps1` exits `0` on `main` and evidence is recorded in `state/completed/TASK-016.md`.
**Budget:** 0.5h active (`0.5–1h`, `95%` confidence)
**Review required:** no   **Risk:** low
**Notes:** Slice `S-002` demo task.

---

## Slice S-003 — Compact Pure-Rust `egui` Desktop GUI, `"Test Mic"` & Windows System Tray (Milestone M1)

### TASK-017: Implement Studio Dark `DesignTokens`, WCAG accessibility test, `strings.rs`, and all 6 `egui` control panels
**Slice:** S-003   **Lane:** noisex-app   **Complexity:** M
**Governs:** `US-001` · `US-002` · `US-003` · `US-004` · `US-005` · `US-006` · `US-008` · `NFR-010`
**Objective:** Implement `crates/noisex-app/src/theme.rs` (`DesignTokens`), centralized `strings.rs`, and all 6 `egui` panels (`HeaderStatusBar`, `PipelineRoutingCard` with `[Virtual Cable]` pills & Loop Guard borders, `DspControlsCard`, `LiveMetersAndMonitorStrip` with `200 ms` ballistic dB meters & `≤ 2`-click `"Test Mic"`, `AdvancedDrawerPanel` incl. `Soft Limiter Ceiling`, and `DiagnosticsFooter`).
**Depends on:** TASK-005
**Required capabilities:** frontend, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/ui_contracts.md` · `contracts/design_system.md` · `contracts/api_contracts.md` · `implementation/frontend_guide.md` · `domain/nfr.md`
**Context pack:** Build strictly against the frozen `EngineHandle` and `EngineTelemetrySnapshot` types from `TASK-003`. Ensure every `StatusBadge` pairs icon + text + semantic color and monospace fonts render numeric meters/stats without horizontal jitter (`contracts/design_system.md`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-app/src/theme.rs`, `crates/noisex-app/src/strings.rs`, `crates/noisex-app/src/panels/**`, `crates/noisex-app/tests/theme_accessibility.rs`
  - EXCLUDED: `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `crates/noisex-core/**`, `.specs/**`
**Tests first:** `crates/noisex-app/tests/theme_accessibility.rs` asserting WCAG 2.2 AA relative luminance contrast `≥ 4.5:1` for all text/surface token pairs (`NFR-010`) and complete `EngineErrorCode` → user-facing message coverage in `strings.rs`.
**Verification target:** `cargo test -p noisex-app --test theme_accessibility && cargo clippy -p noisex-app --all-targets -- -D warnings`
**Done when:** All 6 `egui` panels compile cleanly and pass `theme_accessibility` with 0 warnings; `state/completed/TASK-017.md` written.
**Budget:** 4.5h active (`3.5–6h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Runs in parallel with `S-001` (`TASK-006`..`TASK-010`) and `S-002` (`TASK-011`..`TASK-016`)!

---

### TASK-018: Implement `SystemTrayMenu` (`tray-icon`), 0%-GPU hidden tray lifecycle (`NFR-005`), `DR-008` single-instance guard, and live `MainCompactWindow`
**Slice:** S-003   **Lane:** noisex-app   **Complexity:** M
**Governs:** `US-007` · `US-008` · `US-009` · `DR-004` · `DR-008` · `NFR-005` · `NFR-012`
**Objective:** Wire `MainCompactWindow` (`420×560` logical px) to live `EngineController` + `CpalAudioBackend`, add `tray-icon` `SystemTrayMenu` (`Open noiseX`, `Bypass Noise Cancellation`, `Start / Stop Engine`, `Quit noiseX`), enforce `0` repaints/sec when hidden to tray + `DR-004` `Mic Monitor` shutoff on close, and implement `Local\noiseX_SingleInstance_v1` wakeup guard (`DR-008`).
**Depends on:** TASK-014, TASK-017
**Required capabilities:** frontend, backend, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/ui_contracts.md` · `contracts/user_flows.md` · `domain/domain_rules.md` · `domain/nfr.md` · `implementation/frontend_guide.md`
**Context pack:** Follow the exact visibility-gated repaint pattern in `implementation/frontend_guide.md` (`ViewportCommand::CancelClose` → `notify_ui_visibility(false)` → `ViewportCommand::Visible(false)` → early return before scheduling repaints). Apply `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `main.rs`.
**Scope boundary:**
  - INCLUDED: `crates/noisex-app/src/**`, `assets/**`, `crates/noisex-app/tests/tray_idle_and_mem.rs`
  - EXCLUDED: `Cargo.toml`, `Cargo.lock`, `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `crates/noisex-core/**`, `.specs/**`
**Tests first:** `crates/noisex-app/tests/tray_idle_and_mem.rs` verifying `0` UI repaints scheduled while `window_visible == false`, `< 80 MB` working-set RAM under active `Bidirectional` + `Max` + `DualStereo` (`NFR-005`), `< 800 ms` startup init (`NFR-012`), and second-instance `DR-008` mutex detection.
**Verification target:** `cargo test -p noisex-app && cargo build --release -p noisex-app && cargo clippy --workspace --all-targets -- -D warnings`
**Done when:** Release `noiseX.exe` (`< 25 MB`) builds cleanly and passes `tray_idle_and_mem` and `theme_accessibility`; `state/completed/TASK-018.md` written.
**Budget:** 4.5h active (`3.5–6h`, `80%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Verify tray menu labels match `contracts/ui_contracts.md` verbatim.

---

### TASK-019: Integrate Slice `S-003` onboarding/monitor & tray lifecycle E2E tests (`FLOW-001`, `FLOW-004`)
**Slice:** S-003   **Lane:** noisex-core   **Complexity:** S
**Governs:** `US-008` · `US-009` · `DR-004` · `OBJ-005`
**Objective:** Complete the remaining full-stack E2E tests (`FLOW-001` first-run onboarding + `"Test Mic"` `60 s`/window-close auto-shutoff; `FLOW-004` minimized-tray hot-plug recovery + tray Bypass + clean `Quit`).
**Depends on:** TASK-010, TASK-016, TASK-018
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/user_flows.md` · `domain/user_stories.md` · `implementation/testing_strategy.md`
**Context pack:** Exercise `EngineController` + `MockAudioBackend` through `FLOW-001` and `FLOW-004` transitions including `notify_ui_visibility(false)` auto-shutoff (`DR-004`) and `DR-002` monitor-to-virtual-cable blocking.
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs`, `crates/noisex-core/tests/e2e_flow004_hotplug_and_tray_lifecycle.rs`
  - EXCLUDED: `crates/*/src/**`, `.specs/**`
**Tests first:** `e2e_flow001_outbound_onboarding_and_monitor.rs` and `e2e_flow004_hotplug_and_tray_lifecycle.rs`.
**Verification target:** `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && bash .specs/tools/specs.sh check --strict`
**Done when:** All `FLOW-001`..`FLOW-005` E2E tests pass across the entire workspace; `state/completed/TASK-019.md` written.
**Budget:** 2h active (`1.5–3h`, `90%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Slice `S-003` integration task (single-owner module `noisex-core`).

---

### TASK-020: Author `README.md` VB-Cable quickstart and run Slice `S-003` full MVP release-candidate demo & NFR scorecard
**Slice:** S-003   **Lane:** workspace-infra   **Complexity:** S
**Governs:** `US-001` · `US-002` · `US-003` · `US-004` · `US-005` · `US-006` · `US-007` · `US-008` · `US-009` · `US-010` · `NFR-001` · `NFR-004` · `NFR-005` · `NFR-011` · `NFR-012`
**Objective:** Generate `README.md` (with build/test commands from `implementation/infrastructure.md` and step-by-step Outbound 1-cable, Inbound 1-cable, and Bidirectional 2-cable VB-Cable setup for Zoom/Teams/Discord) and execute `scripts/demos/demo_s003.ps1` verifying all tests, NFR budgets, `< 25 MB` release binary size, and Goal Scorecard metrics.
**Depends on:** TASK-019
**Required capabilities:** testing, docs, devops
**Execution mode:** ai_executable
**Spec refs:** `execution/milestones.md` · `operations/release_plan.md` · `operations/runbook.md` · `implementation/infrastructure.md`
**Context pack:** Prints a formatted Goal Scorecard summary (`OBJ-001`..`OBJ-005`) matching `operations/release_plan.md` §6; owns only `workspace-infra` paths (`README.md`, `scripts/demos/demo_s003.ps1`).
**Scope boundary:**
  - INCLUDED: `README.md`, `scripts/demos/demo_s003.ps1`
  - EXCLUDED: `crates/**`, `.specs/**`
**Tests first:** `demo_s003.ps1` asserts `README.md` exists and exits non-zero if any test, NFR budget, binary size limit (`< 25 MB`), or lint gate fails.
**Verification target:** `pwsh -NoProfile -File scripts/demos/demo_s003.ps1`
**Done when:** `README.md` is complete, `demo_s003.ps1` exits `0` on integrated `main`, and full scorecard output is recorded in `state/completed/TASK-020.md`.
**Budget:** 1.5h active (`1–2h`, `95%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Final Milestone M1 demo & documentation task leading into Gate G4 (Release).

---

### TASK-021: Implement `EngineHandle::set_tx_mute` (`DR-010`), TX-mute DSP atomic, and hotkey/login config fields (`CR-004`)
**Slice:** S-004   **Lane:** noisex-core   **Complexity:** S
**Governs:** `US-011` · `US-012` · `DR-010` · `OBJ-005`
**Objective:** Add the engine half of R2: wait-free TX Mute (TX output silence, RX unaffected, mute overrides bypassed dry audio) and the persisted `launch_at_login`/`hotkey_bypass`/`hotkey_tx_mute` config fields with load-time sanitization, without touching existing Bypass semantics.
**Depends on:** TASK-018
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/api_contracts.md` (`set_tx_mute`) · `contracts/database_schema.md` · `domain/domain_rules.md` (`DR-010`, `DR-011`) · `domain/user_stories.md` (`US-011`, `US-012`)
**Context pack:** Mirror the `set_bypass` atomic pattern (`DspAtomics` in `noisex-dsp`, consumed by `AudioPipeline` TX render); sanitize hotkey strings per `database_schema.md` constraint row (unparseable → defaults, duplicate chord → TX Mute unbound `""`) inside `AppConfig::sanitize_in_place`.
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/src/**`, `crates/noisex-dsp/src/**`, `crates/noisex-core/tests/tx_mute_and_hotkey_config.rs`
  - EXCLUDED: `crates/noisex-app/**`, `crates/noisex-audio/**`, `crates/noisex-cli/**`, `.specs/**`
**Tests first:** `tx_mute_and_hotkey_config.rs` — `test_dr010_tx_mute_silences_tx_output_rx_unaffected`, `test_hotkey_config_defaults_sanitize_and_duplicate_chord_unbinds_mute`, `test_tx_mute_requires_live_tx_pipeline`.
**Verification target:** `cargo test -p noisex-core --test tx_mute_and_hotkey_config && cargo test -p noisex-dsp && cargo clippy --workspace --all-targets -- -D warnings`
**Done when:** TX Mute silences only TX (incl. while bypassed), config round-trips the three new fields with sanitization, `state/completed/TASK-021.md` written.
**Budget:** 3h active (`2.5–4h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** No new dependency in this task; hotkey OS registration lands in TASK-022.

---

### TASK-022: Register rebindable global hotkeys and opt-in `--minimized` login auto-launch in `noisex-app` (`CR-004`)
**Slice:** S-004, S-005   **Lane:** noisex-app   **Complexity:** M
**Governs:** `US-011` · `US-012` · `DR-010` · `DR-011` · `OBJ-005`
**Objective:** Wire the OS-level R2 ergonomics: `global-hotkey` registration for Bypass/TX-Mute from persisted bindings (failure = non-blocking banner, never crash), Advanced Drawer rebind + **Start with Windows** toggle, `HKCU\...\Run` value via `winreg` (safe API only, `#![forbid(unsafe_code)]` intact), and `--minimized` startup (hidden tray; pipelines auto-start iff `auto_start_pipelines`).
**Depends on:** TASK-021
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/ui_contracts.md` (`AdvancedDrawerPanel`, `SystemTrayMenu`) · `contracts/user_flows.md` (`FLOW-006`) · `domain/domain_rules.md` (`DR-011`) · `implementation/infrastructure.md`
**Context pack:** Parse bindings through one shared sanitizer (core config) so GUI, registration, and load path agree; `--minimized` must compose with the `DR-008` single-instance guard (second `--minimized` launch exits `0` without unhiding); self-heal stale Run value on visible launch (`US-012`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-app/src/**`, `crates/noisex-app/tests/hotkeys_and_autostart.rs`, `Cargo.toml`, `crates/noisex-app/Cargo.toml`
  - EXCLUDED: `crates/noisex-core/src/**`, `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `.specs/**`
**Tests first:** `hotkeys_and_autostart.rs` — `test_dr011_login_launch_registers_hkcu_run_minimized_and_starts_hidden`, `test_hotkey_registration_failure_is_nonblocking_and_keeps_previous_binding`, `test_minimized_second_launch_exits_without_unhiding`.
**Verification target:** `cargo test -p noisex-app && cargo clippy --workspace --all-targets -- -D warnings && cargo deny check advisories bans licenses sources`
**Done when:** Default `Ctrl+Alt+B`/`Ctrl+Alt+M` work mid-call apps, rebind/disable persists and re-registers live, login toggle writes/removes only the HKCU Run value, `--minimized` boots hidden, `state/completed/TASK-022.md` written.
**Budget:** 4.5h active (`3.5–6h`, `75%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Adds workspace deps `global-hotkey` + `winreg` (permissive licenses, `cargo deny` clean); verify tray menu labels still match `ui_contracts.md` verbatim.

---

### TASK-023: Integrate Slice `S-004`/`S-005` hotkeys & login-launch E2E tests (`FLOW-006`)
**Slice:** S-004, S-005   **Lane:** noisex-core   **Complexity:** S
**Governs:** `US-011` · `US-012` · `DR-010` · `DR-011` · `OBJ-005`
**Objective:** Prove the full R2 user journey end-to-end at the engine/config level: hotkey-driven mute/bypass equivalents keep RX flowing, `--minimized` + `auto_start_pipelines` restores the persisted mode hidden-to-tray, and malformed/duplicate bindings sanitize deterministically.
**Depends on:** TASK-021, TASK-022
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `contracts/user_flows.md` (`FLOW-006`) · `implementation/testing_strategy.md`
**Context pack:** Exercise `EngineController` + `MockAudioBackend` and persisted `AppConfig`; OS registration/registry glue is covered by TASK-022 app tests — this task covers cross-layer state transitions and config persistence only.
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/tests/e2e_flow006_hotkeys_and_login_launch.rs`
  - EXCLUDED: `crates/*/src/**`, `.specs/**`
**Tests first:** `e2e_flow006_hotkeys_and_login_launch.rs` — `test_flow006_hotkey_mute_bypass_and_minimized_login_resume`, `test_flow006_duplicate_and_invalid_hotkey_bindings_sanitize_deterministically`.
**Verification target:** `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && bash .specs/tools/specs.sh check --strict`
**Done when:** FLOW-001..FLOW-006 all pass workspace-wide; `state/completed/TASK-023.md` written.
**Budget:** 2h active (`1.5–3h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Slice-integration task (single-owner module `noisex-core`).

---

### TASK-024: Document R2 hotkeys/auto-start in `README.md` and run Slice `S-004`/`S-005` demo (`demo_s004.ps1`)
**Slice:** S-004, S-005   **Lane:** workspace-infra   **Complexity:** S
**Governs:** `US-011` · `US-012` · `OBJ-005`
**Objective:** Extend `README.md` with Keyboard Shortcuts + Start-with-Windows sections and execute `scripts/demos/demo_s004.ps1` verifying FLOW-006, workspace tests, `< 25 MB` release binary, and `cargo deny`.
**Depends on:** TASK-023
**Required capabilities:** testing, docs, devops
**Execution mode:** ai_executable
**Spec refs:** `execution/milestones.md` (`S-004`, `S-005`) · `operations/release_plan.md` · `implementation/infrastructure.md`
**Context pack:** Follow the `demo_s003.ps1` scorecard pattern (README/CDX gates first, non-zero exit on any failure); installer explicitly deferred per `CR-004` — document portable ZIP as distribution.
**Scope boundary:**
  - INCLUDED: `README.md`, `scripts/demos/demo_s004.ps1`
  - EXCLUDED: `crates/**`, `.specs/**`
**Tests first:** `demo_s004.ps1` asserts `README.md` contains Keyboard Shortcuts + Start with Windows sections and exits non-zero if any test, budget, or license gate fails.
**Verification target:** `pwsh -NoProfile -File scripts/demos/demo_s004.ps1`
**Done when:** README complete, `demo_s004.ps1` exits `0`, results recorded in `state/completed/TASK-024.md`.
**Budget:** 1.5h active (`1–2h`, `90%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Final Milestone M2 demo task leading into the v1.1 release gate.

---

### TASK-025: Studio Dark Evolved reskin — gradient canvas, circular Suppression dial, and Eco/Max/Bypass + endpoint cards (`CR-006`, `S-006`)

**Slice:** S-006   **Lane:** noisex-app   **Complexity:** M
**Governs:** `US-001` · `US-002` · `US-008` · `NFR-005` · `NFR-010`
**Objective:** Reskin the shipped Studio Dark window (`TASK-017`/`TASK-018`) to the human-approved `CR-006` v1 mockup: gradient canvas on the existing tokens, a circular Suppression Strength dial (centre = Start/Stop) replacing the horizontal slider with identical engine semantics (`set_suppression_strength`, `0–100%`, keyboard `±1%`/`±5%`), Eco/Max/Bypass and endpoint entries as labeled cards (text + icon + color), and mono dBFS/readout footer — with zero changes to `EngineHandle` calls, tray behavior, Advanced Drawer, or hidden-tray repaint gating.
**Depends on:** TASK-022
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `state/change_requests.md` (`CR-006`) · `contracts/design_system.md` · `contracts/ui_contracts.md` (`HeaderStatusBar`, `DspControlsCard`, `PipelineRoutingCard`, `LiveMetersAndMonitorStrip`) · `implementation/frontend_guide.md` · `domain/nfr.md` (`NFR-005`, `NFR-010`)
**Context pack:** Approved v1 SVG mockup is the visual reference (human-backed-up copy; do not embed the image in the binary). Keep every string in `strings.rs`, every engine call identical to today, and status text (`Running`/`Bypassed`/…) paired with color per `NFR-010`. Precondition: `CR-006` approved 2026-12-22 with its `design_system.md`/`ui_contracts.md` amendments already applied — this task never edits `.specs/contracts/**` itself; claim additionally requires `TASK-022` done (see Depends on). Serialized after `TASK-022` because both own `crates/noisex-app/src/**` (disjoint files, same crate).
**Scope boundary:**
  - INCLUDED: `crates/noisex-app/src/theme.rs`, `crates/noisex-app/src/strings.rs`, `crates/noisex-app/src/app.rs`, `crates/noisex-app/src/panels/header.rs`, `crates/noisex-app/src/panels/dsp_card.rs`, `crates/noisex-app/src/panels/meters_strip.rs`, `crates/noisex-app/src/panels/routing_card.rs`, `crates/noisex-app/src/panels/footer.rs`, `crates/noisex-app/src/panels/mod.rs`, `crates/noisex-app/src/panels/suppression_dial.rs`, `crates/noisex-app/tests/theme_accessibility.rs`, `crates/noisex-app/tests/studio_dark_evolved.rs`
  - EXCLUDED: `crates/noisex-core/**`, `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `crates/noisex-cli/**`, `crates/noisex-app/src/tray.rs`, `crates/noisex-app/src/panels/advanced_drawer.rs`, `Cargo.toml`, `.specs/**` (except own `state/completed/TASK-025.md` evidence)
**Tests first:** `studio_dark_evolved.rs` — `test_dial_value_angle_mapping_roundtrip_0_100`, `test_dial_keyboard_steps_plus1_plus5`, `test_selected_card_state_is_text_not_color_only`, `test_hidden_tray_zero_repaints_preserved`; extend `theme_accessibility.rs` so every new/changed text-on-surface token pair asserts `≥ 4.5:1`.
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash .specs/tools/specs.sh check --strict`
**Done when:** Dial drag + keyboard + centre Start/Stop preserve today's `set_suppression_strength` / `start_engine` / `stop_engine` behavior exactly; Eco/Max/Bypass and endpoint cards show selected state in text; window matches the approved mockup at `420×560` across `100%–200%` DPI without clipping or horizontal scroll; hidden-to-tray still draws `0` widgets (`NFR-005`); `state/completed/TASK-025.md` written with human-verified mockup walkthrough.
**Budget:** 5h active (`4–7h`, `70%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** v1 only — photo hero, vertical title text, rainbow/temperature elements, and phone-shell framing from the reference image are explicitly out of scope (`CR-006` Option B rejected). No new dependency. Follow-ups ("keep improving later") become new tasks, not scope here.

---

### TASK-026: Dependency hygiene — remove unused deps flagged by `cargo::unused_dependencies` (`CR-007` item 4)
**Slice:** S-000   **Lane:** workspace-infra   **Complexity:** XS
**Governs:** `CR-007` item 4
**Objective:** Remove the two verified-unused dependency edges so `cargo check --workspace` emits zero `unused dependency` warnings with zero behavior change: (a) drop `thiserror` from `noisex-dsp` `[dependencies]` (zero usages in crate sources); (b) move `noisex-dsp` from `noisex-audio` `[dependencies]` to a new `[dev-dependencies]` section — its only use is the `#[cfg(test)]` crate-boundary assertion (`noisex_dsp::crate_boundary_id()` at `src/lib.rs:33`).
**Depends on:** —
**Required capabilities:** rust
**Execution mode:** ai_executable
**Spec refs:** `state/change_requests.md` (`CR-007` item 4) · `implementation/infrastructure.md` §Project commands
**Context pack:** Verified 2026-12-23 on `main`: `cargo check -j 2 --workspace` warns `unused dependency thiserror (crates/noisex-dsp/Cargo.toml:13)` and `unused dependency noisex-dsp (crates/noisex-audio/Cargo.toml:14)`; `noisex-audio` has no `[dev-dependencies]` section yet. `Cargo.lock` regeneration is a documented deviation (as in TASK-022).
**Scope boundary:**
  - INCLUDED: `crates/noisex-dsp/Cargo.toml`, `crates/noisex-audio/Cargo.toml`, `crates/noisex-dsp/tests/dependency_hygiene.rs`, `crates/noisex-audio/tests/dependency_hygiene.rs`, `Cargo.lock`
  - EXCLUDED: all other crate sources, `Cargo.toml` (workspace root), `.github/**`, `.specs/**` (except own `state/completed/TASK-026.md` evidence)
**Tests first:** `crates/noisex-dsp/tests/dependency_hygiene.rs` — `test_no_unused_declared_dependencies_in_noisex_dsp` (asserts no `thiserror` line under `[dependencies]`; fails before the change); `crates/noisex-audio/tests/dependency_hygiene.rs` — `test_noisex_dsp_is_dev_dependency_only_in_noisex_audio` (asserts `noisex-dsp` absent from `[dependencies]` and present under `[dev-dependencies]`; fails before the change).
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check advisories bans licenses sources && bash .specs/tools/specs.sh check --strict`, plus `cargo check --workspace` reporting zero `unused dependency` warnings and `bash .specs/tools/specs.sh scope TASK-026 main` → scope OK.
**Done when:** Both hygiene tests green; zero manifest warnings; all canonical gates pass; `state/completed/TASK-026.md` written.
**Budget:** 1h active (`0.5–1.5h`, `80%` confidence)
**Review required:** no   **Risk:** low
**Notes:** Pure manifest change; no source edits; `cargo deny` must stay clean (licenses/bans unaffected; `thiserror` remains in `[workspace.dependencies]` for crates that use it).

---

### TASK-027: v1.1.0 release candidate — version alignment, reproducible packaging script, and budget-verified artifacts (`CR-007` item 2)
**Slice:** S-006   **Lane:** workspace-infra   **Complexity:** S
**Governs:** `CR-007` item 2
**Objective:** Make the release cut reproducible and verified: (a) align workspace version `0.1.0` → `1.1.0` so crate metadata matches the release line (v1.0.0 shipped as `0.1.0`); (b) add `scripts/release/package_release.ps1` building the release binary set and portable ZIP `noiseX-v1.1.0-x86_64-pc-windows-msvc.zip` + SHA-256, asserting the exe size `< 25 MB`; (c) run `demo_s004.ps1` (Eco/Max RTF + latency + size budgets) against the RC build; (d) write evidence. Tagging `v1.1.0` and publishing the GitHub Release are explicitly OUT of scope — they require human sign-off (`CR-007` decision).
**Depends on:** TASK-026
**Required capabilities:** rust, testing, devops
**Execution mode:** ai_executable
**Spec refs:** `state/change_requests.md` (`CR-007` item 2) · `operations/release_plan.md` · `implementation/infrastructure.md` §Project commands
**Context pack:** The v1.0.0 ZIP was produced ad hoc (no script); workspace `[workspace.package] version = "0.1.0"` at `Cargo.toml:12`. Verified budgets at `demo_s004`: Eco RTF 0.0150 / 23 ms, Max RTF 0.0148 / 33 ms, `noiseX.exe` 13.88 MB. ZIP naming follows the v1.0.0 artifact (`noiseX-v1.0.0-x86_64-pc-windows-msvc.zip`). RC artifacts stay local (never committed).
**Scope boundary:**
  - INCLUDED: `Cargo.toml`, `Cargo.lock`, `scripts/release/package_release.ps1`, `crates/noisex-app/tests/release_readiness.rs`
  - EXCLUDED: `crates/**` sources, `README.md`, `.github/**`, `.gitignore`, `.specs/**` (except own `state/completed/TASK-027.md` evidence)
**Tests first:** `crates/noisex-app/tests/release_readiness.rs` — `test_workspace_version_matches_release_line_1_1` (asserts `env!("CARGO_PKG_VERSION")` starts with `1.1.`; fails at `0.1.0`), `test_release_packaging_script_exists_and_hashes_zip` (asserts `scripts/release/package_release.ps1` exists and references SHA-256 + the versioned ZIP name; fails before the script exists).
**Verification target:** canonical gates + `pwsh -NoProfile -File scripts/release/package_release.ps1` (produces ZIP + SHA-256; size assertions pass) + `pwsh -NoProfile -File scripts/demos/demo_s004.ps1` → PASSED.
**Done when:** Workspace version is `1.1.0`; the packaging script reproducibly emits the portable ZIP + SHA-256 with the exe-size budget asserted; `demo_s004.ps1` PASSED; `state/completed/TASK-027.md` written with artifact paths and hashes; `v1.1.0` tag + GitHub Release recorded as pending explicit human sign-off.
**Budget:** 2h active (`1–3h`, `75%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Publishing (tag push + GitHub Release + asset upload) is a separate human-approved step per `AGENTS.md` A2 gates. MSI/winget follow-ups are deferred with `CR-007` item 3.

---

### TASK-028: Stabilize flaky CI Stage 7 cold-start smoke — warm-up + min-of-2, budget unchanged (`NFR-012`)
**Slice:** S-000   **Lane:** workspace-infra   **Complexity:** XS
**Governs:** `NFR-012` · `TASK-002` (CI deliverable)
**Objective:** De-flake GitHub Actions Stage 7 ("Release binary size and cold startup smoke"): the measured `noisex-cli devices` run includes first-execution page-cache warming of a freshly linked binary on a cold shared runner, which is not what `NFR-012` (engine/window init budget) measures. Add one discarded warm-up run, then measure up to two runs and require the minimum < 800 ms (budget unchanged), logging every timing. Local budgets and all other stages untouched; no Rust code changes.
**Depends on:** TASK-002, TASK-027
**Required capabilities:** devops
**Execution mode:** ai_executable
**Spec refs:** `domain/nfr.md` (`NFR-012`) · `.github/workflows/ci.yml` (Stage 7)
**Context pack:** Flake evidence: CI run `51339405476` (chore(specs) after TASK-026) failed with cold init `1388 ms > 800 ms` while the identical tree passed in run `51339343888` ~40 minutes earlier; local runs are consistently far below budget. The fix stays inside the workflow.
**Scope boundary:**
  - INCLUDED: `.github/workflows/ci.yml`
  - EXCLUDED: `crates/**`, `scripts/**`, `.specs/**` (except own `state/completed/TASK-028.md` evidence and coordination bookkeeping)
**Tests first:** failing CI run `51339405476` recorded pre-implementation (Stage 7 cold init 1388 ms). The modified Stage 7 asserts: one discarded warm-up run, then min-of-2 measured runs < 800 ms with all timings logged; stage still fails when both measured runs exceed budget.
**Verification target:** canonical gates + CI run green on the merge commit with Stage 7 logs showing warm-up + two measured timings.
**Done when:** Stage 7 logs warm-up + two measured timings and enforces min < 800 ms; CI green on `main`; `state/completed/TASK-028.md` written with run IDs.
**Budget:** 0.5h active (`0.5–1h`, `85%` confidence)
**Review required:** yes   **Risk:** low
**Notes:** Keep the 800 ms budget — do not weaken `NFR-012`; only remove first-execution disk-cache noise from the measurement.

---

### TASK-029: Skeuomorphic control-surface reskin — light metal panel, rotor rotary, toggles, switch-bank, transport keys (`CR-008`, `S-007`)

**Slice:** S-007   **Lane:** noisex-app   **Complexity:** M
**Governs:** `US-001` · `US-002` · `US-003` · `US-008` · `NFR-005` · `NFR-010`
**Objective:** Restyle the shipped window to the supplied skeuomorphic reference (`skeuomorphic_control_surface_reference_v2.html`) with zero behaviour change: light metal canvas/raised/recessed materials, rotor-only Suppression rotary (existing angle/keyboard logic untouched) with red power centre = Start/Stop, ON/OFF toggle widgets for Bypass and `"Test Mic"`, switch-bank cells for Eco/Max, transport-key styling for header Start/Stop + Refresh, and a status LED on a dark pill. Identical `EngineHandle` calls, strings, focus order, and hidden-tray `0%` GPU gating.
**Depends on:** TASK-025
**Required capabilities:** testing, rust
**Execution mode:** ai_executable
**Spec refs:** `state/change_requests.md` (`CR-008`) · `contracts/design_system.md` (Skeuomorphic amendments) · `contracts/ui_contracts.md` · `implementation/frontend_guide.md` (skeuomorphic widget pattern) · `domain/nfr.md` (`NFR-005`, `NFR-010`)
**Context pack:** Reference interactions are the contract: bezels/tracks/labels fixed, only rotors/knobs move; rotary drag is vertical delta clamped `-135°..+135°` (the shipped angle-drag mapping is equivalent and its tests in `studio_dark_evolved.rs` must pass unchanged — do not touch the pure mapping fns). Preserve `app.rs` hotkey polling (`HotkeyController::poll_action`), `--minimized` startup, and tray paths exactly — `app.rs` may change only around the canvas paint call. Bright cyan/emerald paint goes only on dark bezels/pills; all text on the light panel uses the dark ink/status tokens so `theme_accessibility` keeps `≥ 4.5:1`.
**Scope boundary:**
  - INCLUDED: `crates/noisex-app/src/theme.rs`, `crates/noisex-app/src/strings.rs`, `crates/noisex-app/src/app.rs`, `crates/noisex-app/src/panels/mod.rs`, `crates/noisex-app/src/panels/skeuo.rs`, `crates/noisex-app/src/panels/suppression_dial.rs`, `crates/noisex-app/src/panels/header.rs`, `crates/noisex-app/src/panels/dsp_card.rs`, `crates/noisex-app/src/panels/meters_strip.rs`, `crates/noisex-app/tests/theme_accessibility.rs`, `crates/noisex-app/tests/skeuomorphic_surface.rs`
  - EXCLUDED: `crates/noisex-core/**`, `crates/noisex-dsp/**`, `crates/noisex-audio/**`, `crates/noisex-cli/**`, `crates/noisex-app/src/tray.rs`, `crates/noisex-app/src/panels/advanced_drawer.rs`, `crates/noisex-app/src/panels/routing_card.rs`, `crates/noisex-app/src/panels/footer.rs`, `Cargo.toml`, `.specs/**` (except own `state/completed/TASK-029.md` evidence)
**Tests first:** `skeuomorphic_surface.rs` — `test_toggle_state_labels_pair_text_with_switch_position`, `test_power_button_off_state_is_desaturated_and_labeled`, `test_led_cyan_on_dark_bezel_meets_nontext_contrast`, `test_status_text_on_light_panel_meets_aa`; extend `theme_accessibility.rs` pairs to the light palette (ink/muted/status variants on canvas + card). Existing `studio_dark_evolved.rs` dial tests unchanged and green.
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check advisories bans licenses sources && bash .specs/tools/specs.sh check --strict`
**Done when:** Rotor drag/keys/`%` readout and centre power behave byte-identically to `TASK-025`; Bypass + Test Mic toggles show text state (`ON`/`OFF`) with knob position; Eco/Max switch-bank shows selected text + LED; header keys keep the same enabled semantics; window reads as the reference at `420×560` across `100%–200%` DPI with no clipping; hidden-to-tray still draws `0` widgets incl. all skeuo painting; `hotkeys_and_autostart` regression green; `state/completed/TASK-029.md` written with human-verified reference walkthrough.
**Budget:** 6h active (`5–8h`, `65%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Unmapped reference elements (jog, mini-knobs, faders, volume, playback/record transport, grille) stay out — no engine control exists for them and recording live audio is forbidden (`DR-006`). Advanced Drawer keeps native widgets on the light visuals.

---

### TASK-030: Fix live render-callback channel-conversion underrun — mono↔stereo pop size mismatch (`UAT-02`/`UAT-03` defect)
**Slice:** S-002   **Lane:** noisex-core   **Complexity:** S
**Governs:** `US-003` · `US-004` · `OBJ-002` · `DR-005` · `CR-004`
**Objective:** Fix the real-device render path defect found by live VB-Cable UAT (2026-12-23, real `CpalAudioBackend`, release build): when DSP channel count differs from the output device, the render callback pops the wrong number of samples from the device-channel output ring — mono DSP → stereo device pops `frames` samples instead of `frames × 2` (and stereo DSP → mono device pops `frames × 2` instead of `frames`). The ring therefore saturates at capacity−240 frames, every worker push truncates and counts an XRun (~100/s), the `CR-004` PI controller pins at +5000 ppm, and telemetry latency reads ~196 ms instead of ~23 ms. Extract the conversion pop into a testable helper with correct per-branch sizes (equal channels pop direct; mono→stereo pops `frames × out_channels` then extracts channel 0; stereo→mono pops `frames` samples direct, the ring already holding mono device samples). Zero behavior change for equal-channel paths; no DSP, ring, or resampler changes.
**Depends on:** TASK-013
**Required capabilities:** rust, testing
**Execution mode:** ai_executable
**Spec refs:** `operations/release_plan.md` (`UAT-02`, `UAT-03`) · `domain/domain_rules.md` (`DR-005`) · `domain/nfr.md` (`NFR-001`, `NFR-002`)
**Context pack:** Evidence: live harness on headset mic → CABLE Input showed `out_xrun` +~100/s with `out_avail` pinned at 7952/8192 frames and drift at exactly +5000.0 ppm (the `MAX_DRIFT_RATIO_OFFSET` clamp), in both debug and release; `MockAudioBackend` cannot catch this because its render sink bypasses the pipeline callback's channel-conversion branch. Equal-channel (DualStereo→stereo) paths are unaffected and must stay byte-identical.
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/src/pipeline.rs`
  - EXCLUDED: `crates/noisex-audio/**`, `crates/noisex-dsp/**`, `crates/noisex-app/**`, `crates/noisex-cli/**`, `Cargo.toml`, `.specs/**` (except own `state/completed/TASK-030.md` evidence)
**Tests first:** in-module unit tests in `pipeline.rs` — `test_render_pop_mono_to_stereo_consumes_full_frames`, `test_render_pop_stereo_to_mono_consumes_exact_frames`, `test_render_pop_equal_channels_passthrough` (each pushes known frames into a real `SpscAudioRing` and asserts full consumption + sample placement; first two fail against the current callback logic).
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash .specs/tools/specs.sh check --strict`, plus live VB-Cable re-verification (release, real backend): TX 6 s soak with output-XRun delta 0, drift within ±500 ppm, telemetry latency < 50 ms.
**Done when:** New unit tests green; workspace gates green; live re-verification shows 0 output XRuns over the soak with sane drift/latency; `state/completed/TASK-030.md` written.
**Budget:** 2h active (`1–3h`, `75%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Defect fix found by first live-device UAT (VB-Cable installed 2026-12-23); no contract change. The 2-cable bidirectional sub-case of `UAT-03` remains human-blocked (second VB-Cable capture endpoint absent; detector groups all `VB-Audio Virtual Cable` names under `vb-cable-default`).

---

### TASK-031: Damp live PI drift-loop oscillation — gain/smoothing retune for WASAPI fill sawtooth (`CR-004` follow-up)
**Slice:** S-002   **Lane:** noisex-audio   **Complexity:** S
**Governs:** `OBJ-002` · `CR-004` · `NFR-002`
**Objective:** Stabilize the `PiDriftController` on real WASAPI devices: after `TASK-030`, live TX on VB-Cable runs 0-XRun but `drift_ppm` oscillates transiently toward the ±5000 ppm clamps because instantaneous ring fill sawtooths ±480 frames per 10 ms WASAPI period and `kp = 2.5e-5` turns ±120-frame wander into ±3000 ppm proportional swings. Retune smoothing/gains (keep the ±0.5% clamp and integral steady-state accuracy) so the simulated ±150 ppm convergence tests stay green AND live drift stays within ±500 ppm after a 3 s warm-up over a 15 s soak. No pipeline pop/logic changes beyond what the retune needs.
**Depends on:** TASK-012, TASK-030
**Required capabilities:** rust, testing
**Execution mode:** ai_executable
**Spec refs:** `domain/nfr.md` (`NFR-002`) · `operations/release_plan.md` (`UAT-03`)
**Context pack:** Measured live 2026-12-23 (headset mic → CABLE Input, release): drift sequence −5000, −5000, +2731, +2300, −2637, … ppm at 1 s sampling with 0 XRuns; 200 ms fill-averaging alone (pipeline-side) did not measurably damp it, so the fix belongs in controller gains/smoothing in `resampler.rs`. Simulated `drift_stability` tests (exact-rate mock clocks) must remain green — they are the regression guard for steady-state accuracy.
**Scope boundary:**
  - INCLUDED: `crates/noisex-audio/src/resampler.rs`, `crates/noisex-core/src/pipeline.rs`
  - EXCLUDED: `crates/noisex-dsp/**`, `crates/noisex-app/**`, `crates/noisex-cli/**`, `Cargo.toml`, `.specs/**` (except own `state/completed/TASK-031.md` evidence)
**Tests first:** in-module `resampler.rs` tests — `test_pi_drift_damps_wasapi_fill_sawtooth` (feed fill alternating 240↔1200 frames every update for 600 steps; assert |drift| < 500 ppm after step 300 — fails at current gains), keep existing ±150 ppm convergence assertions green.
**Verification target:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash .specs/tools/specs.sh check --strict`, plus live VB-Cable re-verification: 15 s TX soak, 0 XRuns, |drift_ppm| ≤ 500 after 3 s warm-up.
**Done when:** Sawtooth unit test green; simulated drift suites green; live soak meets the drift bound with 0 XRuns; `state/completed/TASK-031.md` written.
**Budget:** 2h active (`1–3h`, `65%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Tuning task — prefer the smallest gain/smoothing change that satisfies both simulated and live criteria; do not weaken the ±0.5% clamp or `NFR-002` accuracy.

---

### TASK-032: Replace fill-sampled drift feed with frame-count rate estimator (`CR-004` follow-up, DRAFT for approval)
**Slice:** S-002   **Lane:** noisex-core   **Complexity:** M
**Governs:** `OBJ-002` · `CR-004` · `NFR-002`
**Objective:** Eliminate residual live drift oscillation (±600 ppm typical with transients to ~3300 ppm after `TASK-031`) by estimating clock skew from frame counts instead of instantaneous ring fill: count input frames consumed by the worker and output frames popped by the render callback (atomic counters) over a 1 s window; skew_ppm = (in_rate − out_rate) / out_rate × 1e6 measures the true device-clock ratio independent of WASAPI fill sawtooth phase. Feedforward ratio `1 − adj` from the measured skew (clamped ±0.5%) plus a small fill-PI trim to hold the ring midpoint. Keep `update_from_ring_fill` semantics for simulated soaks or migrate the sim harness to the new API — either way `NFR-002` simulated criteria stay green. Live criterion: |drift_ppm| ≤ 500 after 3 s warm-up over a 15 s soak, 0 XRuns.
**Depends on:** TASK-012, TASK-030, TASK-031
**Required capabilities:** rust, testing, backend
**Execution mode:** ai_executable
**Spec refs:** `domain/nfr.md` (`NFR-002`) · `operations/release_plan.md` (`UAT-03`) · `state/completed/TASK-031.md` (rejected gain experiments)
**Context pack:** PI-on-fill cannot fully damp on WASAPI: fill sawtooths ±480 frames per 10 ms callback period and worker sampling beats against it; gain-only retunes either re-pin at ±5000 ppm or starve the ratio-quantization dither the simulated soak depends on (measured matrix in `TASK-031` evidence). Frame counts over a window are phase-immune. Render callback must stay wait-free (one atomic add of popped frames is acceptable, `DR-005`).
**Scope boundary:**
  - INCLUDED: `crates/noisex-core/src/pipeline.rs`, `crates/noisex-audio/src/resampler.rs`, `crates/noisex-audio/tests/drift_stability.rs`
  - EXCLUDED: `crates/noisex-dsp/**`, `crates/noisex-app/**`, `crates/noisex-cli/**`, `Cargo.toml`, `.specs/**` (except own `state/completed/TASK-032.md` evidence)
**Tests first:** unit tests for the rate estimator (synthetic frame-count series at ±150 ppm → estimate within ±25 ppm after 1 window; sawtooth phase does not perturb estimate); simulated soak migrated/kept green; live VB-Cable soak as above.
**Verification target:** canonical gates + live 15 s soak (0 XRuns, |drift| ≤ 500 ppm after warm-up).
**Done when:** Estimator unit tests green; simulated soaks green; live criterion met; `state/completed/TASK-032.md` written.
**Budget:** 4h active (`3–6h`, `60%` confidence)
**Review required:** yes   **Risk:** medium
**Notes:** Drafted 2026-12-23 from `TASK-031` evidence; implement on approval. If the estimator proves noisier than the retuned PI on real hardware, keep `TASK-031` gains and close this task as rejected with measurements.

---

## Task index

| ID | Title | Slice | Lane | Complexity | Depends on |
|---|---|---|---|:-:|---|
| `TASK-001` | Bootstrap 5-crate Rust 1.87+ workspace, pinned `Cargo.lock`, lint/license policies & `AGENTS.md` | `S-000` | `workspace-infra` | `S` | — |
| `TASK-002` | Add GitHub Actions Windows CI workflow enforcing all 7 quality & budget gates | `S-000` | `workspace-infra` | `S` | `TASK-001` |
| `TASK-003` | Implement skeleton vertical path (`AppConfig` ↔ `EngineController` + `MockAudioBackend` ↔ CLI/app stub) | `S-000` | `core-skeleton` | `M` | `TASK-001` |
| `TASK-004` | Integrate Slice `S-000` walking-skeleton E2E smoke test | `S-000` | `noisex-core` | `XS` | `TASK-002`, `TASK-003` |
| `TASK-005` | Create & run Slice `S-000` walking-skeleton reproducible demo script | `S-000` | `workspace-infra` | `XS` | `TASK-004` |
| `TASK-006` | Implement classical 48 kHz filters, `CR-001`/`CR-002` metrics, `DR-007` sanitizer & `Eco` (`nnnoiseless`) denoiser | `S-001` | `noisex-dsp` | `M` | `TASK-005` |
| `TASK-007` | Implement `Max` (`DeepFilterNet3_ll` on `tract-onnx 0.23`) denoiser, `CR-003` `DspChain`, Bypass & zero-alloc proof | `S-001` | `noisex-dsp` | `M` | `TASK-006` |
| `TASK-008` | Implement `noisex-cli` (`devices`, streaming `process`, `bench --assert-budgets`) & WAV fixtures | `S-001` | `noisex-cli` | `M` | `TASK-007` |
| `TASK-009` | Integrate Slice `S-001` CLI contract, SNR quality & RTF budget E2E test suite (`FLOW-005`) | `S-001` | `noisex-cli` | `S` | `TASK-008` |
| `TASK-010` | Create & run Slice `S-001` WAV denoising & RTF benchmark demo script | `S-001` | `workspace-infra` | `XS` | `TASK-009` |
| `TASK-011` | Implement `CpalAudioBackend` (`Wasapi` + `Asio`), Virtual Cable detector, `MmcssGuard` & `MockAudioBackend` | `S-002` | `noisex-audio` | `M` | `TASK-005` |
| `TASK-012` | Implement wait-free `SpscAudioRing` (`rtrb`) & `AdaptiveResampler` (`rubato 5.1` + `CR-004` PI drift controller) | `S-002` | `noisex-audio` | `M` | `TASK-011` |
| `TASK-013` | Implement `RoutingValidator` (`DR-001`..`DR-003`), atomic `ConfigStore` & 3-way `AudioPipeline` (`TX`/`RX`, stereo) | `S-002` | `noisex-core` | `M` | `TASK-007`, `TASK-012` |
| `TASK-014` | Implement `MicMonitorController` (`DR-004`), hot-plug `2 s` reconnect supervisor (`DR-009`) & privacy guard (`DR-006`) | `S-002` | `noisex-core` | `M` | `TASK-013` |
| `TASK-015` | Integrate Slice `S-002` E2E bidirectional routing, ASIO hybrid & stereo panning suite (`FLOW-002`, `FLOW-003`) | `S-002` | `noisex-core` | `S` | `TASK-014` |
| `TASK-016` | Create & run Slice `S-002` multi-backend routing & clock-drift demo script | `S-002` | `workspace-infra` | `XS` | `TASK-015` |
| `TASK-017` | Implement Studio Dark `DesignTokens`, WCAG test, `strings.rs` & all 6 `egui` control panels | `S-003` | `noisex-app` | `M` | `TASK-005` |
| `TASK-018` | Implement `SystemTrayMenu`, 0%-GPU hidden tray lifecycle (`NFR-005`), `DR-008` single-instance & `MainCompactWindow` | `S-003` | `noisex-app` | `M` | `TASK-014`, `TASK-017` |
| `TASK-019` | Integrate Slice `S-003` onboarding/monitor & tray E2E tests (`FLOW-001`, `FLOW-004`) | `S-003` | `noisex-core` | `S` | `TASK-010`, `TASK-016`, `TASK-018` |
| `TASK-020` | Author `README.md` VB-Cable quickstart & run Slice `S-003` full MVP demo & NFR scorecard | `S-003` | `workspace-infra` | `S` | `TASK-019` |
| `TASK-021` | Implement `EngineHandle::set_tx_mute` (`DR-010`), TX-mute DSP atomic & hotkey/login config fields | `S-004` | `noisex-core` | `S` | `TASK-018` |
| `TASK-022` | Register rebindable global hotkeys & opt-in `--minimized` login auto-launch in `noisex-app` | `S-004`, `S-005` | `noisex-app` | `M` | `TASK-021` |
| `TASK-023` | Integrate Slice `S-004`/`S-005` hotkeys & login-launch E2E tests (`FLOW-006`) | `S-004`, `S-005` | `noisex-core` | `S` | `TASK-021`, `TASK-022` |
| `TASK-024` | Document R2 hotkeys/auto-start in `README.md` & run Slice `S-004`/`S-005` demo (`demo_s004.ps1`) | `S-004`, `S-005` | `workspace-infra` | `S` | `TASK-023` |
| `TASK-025` | Studio Dark Evolved reskin — gradient canvas, circular Suppression dial & Eco/Max/Bypass + endpoint cards (`CR-006`) | `S-006` | `noisex-app` | `M` | `TASK-022` |
| `TASK-026` | Dependency hygiene — remove unused deps flagged by `cargo::unused_dependencies` (`CR-007` item 4) | `S-000` | `workspace-infra` | `XS` | — |
| `TASK-027` | v1.1.0 release candidate — version alignment, packaging script & budget-verified artifacts (`CR-007` item 2) | `S-006` | `workspace-infra` | `S` | `TASK-026` |
| `TASK-028` | Stabilize flaky CI Stage 7 cold-start smoke — warm-up + min-of-2, budget unchanged (`NFR-012`) | `S-000` | `workspace-infra` | `XS` | `TASK-002`, `TASK-027` |
| `TASK-029` | Skeuomorphic control-surface reskin — light metal panel, rotor rotary, toggles, switch-bank, transport keys (`CR-008`) | `S-007` | `noisex-app` | `M` | `TASK-025` |
| `TASK-030` | Fix live render-callback channel-conversion underrun — mono↔stereo pop size mismatch (`UAT-02`/`UAT-03` defect) | `S-002` | `noisex-core` | `S` | `TASK-013` |
| `TASK-031` | Damp live PI drift-loop oscillation — gain/smoothing retune for WASAPI fill sawtooth (`CR-004` follow-up) | `S-002` | `noisex-audio` | `S` | `TASK-012`, `TASK-030` |
| `TASK-032` | Replace fill-sampled drift feed with frame-count rate estimator (`CR-004` follow-up, DRAFT for approval) | `S-002` | `noisex-core` | `M` | `TASK-012`, `TASK-030`, `TASK-031` |

*Status is not listed here. Run `bash .specs/tools/specs.sh status` or read the derived `coordination/task_board.md`.*
