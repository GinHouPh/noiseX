---
task: TASK-007
session: gm-20261218-132000
completed_at: 2026-12-22T10:42:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-007
- **Files created:** `crates/noisex-dsp/src/dfnet3.rs`, `crates/noisex-dsp/src/chain.rs`, `crates/noisex-dsp/tests/realtime_no_alloc.rs`, `crates/noisex-dsp/tests/snr_quality.rs`
- **Files modified (within scope):** `crates/noisex-dsp/build.rs`, `crates/noisex-dsp/src/denoiser.rs`, `crates/noisex-dsp/src/lib.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-007 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dr005_zero_heap_alloc_on_dsp_hot_path`
  - `test_us002_bypass_crossfade_has_no_click_discontinuity`
  - `test_cr003_zero_strength_preserves_lookahead_aligned_dry_signal`
  - `test_nfr003_eco_and_max_achieve_at_least_18db_noise_floor_reduction_without_clipping`
  - (commit `913ddab` failed before `dfnet3.rs` and `chain.rs` were implemented)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -p noisex-dsp --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `cargo test --release -p noisex-dsp` → exit 0 (`10 passed, 0 failed` across unit, `nan_and_denormal_guard`, `realtime_no_alloc`, and `snr_quality`)
  - `bash .specs/tools/specs.sh scope TASK-007 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-005` & `NFR-006`: `CountingAlloc` global allocator verified **`0` heap allocations** across 10,000 real-time frames (`100.0 s` audio in `9.95 s`) with live `Eco` ↔ `Max` switching, `Suppression Strength` sweeps, and `Bypass Mode` toggling.
  - `CR-003`: Verified sample-accurate `960`-sample (`20.0 ms`) and `480`-sample (`10.0 ms`) dry delay-line alignment (`diff < 1e-4`).
  - `US-002` AC3 & Edge: Verified `5.0 ms` (`240`-sample) Bypass crossfade (`step transient < -60 dBFS`) and eliminated `nnnoiseless` internal `BIQUAD_HP` x86 subnormal stall via `±1e-15` Nyquist anti-denormal bias.
  - `NFR-003` & `ADR-008`: Verified `≥ 18.0 dB` stationary + transient keyboard-click noise floor attenuation on both `Eco` and `Max` (`Max >= Eco`) with `0` NaNs and `peak <= -0.1 dBFS`.
- **Acceptance criteria:**
  - [x] `SPK-001` recorded, `ADR-008` Zero-Alloc Hybrid `MaxDenoiserStage` implemented, and `realtime_no_alloc` + `snr_quality` green in `--release`.
- **Assumptions & limitations:** `A-003` closed via `ADR-008` / `CR-002` (`baseline/v1.2`); `R-003` mitigated.
- **Spec impact:** `CR-002` (`ADR-008`) applied prior to task implementation on `baseline/v1.2`.
