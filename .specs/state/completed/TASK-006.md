---
task: TASK-006
session: gm-20261218-132000
completed_at: 2026-12-22T09:50:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-006
- **Files created:** `crates/noisex-dsp/src/metrics.rs`, `crates/noisex-dsp/src/filters.rs`, `crates/noisex-dsp/src/denoiser.rs`, `crates/noisex-dsp/tests/nan_and_denormal_guard.rs`
- **Files modified (within scope):** `crates/noisex-dsp/src/lib.rs`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-006 main` → `scope OK`)
- **Tests seen failing first:**
  - `test_dr007_parameter_clamping_denormal_and_nan_protection`
  - `test_us002_hpf_80hz_attenuates_30hz_rumble_and_preserves_speech_band`
  - `test_us002_vad_noise_gate_hold_release_and_fast_attack`
  - `test_cr001_and_cr002_downmix_and_silence_floor_formulas`
  - `test_eco_rnnoise_attenuates_broadband_noise_floor`
  - (commit `2ad4a42` failed before `metrics.rs`, `filters.rs`, and `denoiser.rs` were implemented)
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo test -p noisex-dsp` → exit 0 (`6 passed, 0 failed`)
  - `cargo clippy -p noisex-dsp --all-targets -- -D warnings` → exit 0 (0 warnings)
  - `bash .specs/tools/specs.sh scope TASK-006 main` → exit 0 (`scope OK`)
- **Rules & invariants:**
  - `DR-005`: Pre-warmed `nnnoiseless` `OnceCell` + `easyfft` thread-local FFT scratch buffers in `EcoDenoiserStage::warm_up_current_thread()` and `reset()` via 5 zero-frame flush without heap allocations.
  - `DR-007`: Verified parameter clamping, `NaN`/`Inf` rejection, `< 1e-30` denormal flushing, and `≤ -0.1 dBFS` (`0.98855`) peak ceiling across 6,000 frames (60s).
  - `CR-001` & `CR-002`: Verified stereo-to-mono linear average (`0.5 * (L + R)`), `0`-channel division safety, and `-96.0 dBFS` silence floor.
- **Acceptance criteria:**
  - [x] `US-001` (`Eco` stationary broadband noise reduction `≥ 15 dB` in unit test; full WAV fixture `≥ 18 dB` in `TASK-007`)
  - [x] `US-002` (`80 Hz` Butterworth HPF `≥ 15 dB` @ `30 Hz` and `≤ ±0.5 dB` @ `300–3400 Hz`; `VadNoiseGate` `150 ms` hold, `80 ms` release `≥ 20 dB`, `≤ 5 ms` attack; `SoftLimiter` `≤ -0.1 dBFS`)
- **Assumptions & limitations:** none
- **Spec impact:** none
