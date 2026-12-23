---
task: TASK-031
session: gm-20261218-132000
completed_at: 2026-12-23T18:35:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-031
- **Files modified (within scope):** `crates/noisex-audio/src/resampler.rs` (only; `pipeline.rs` unchanged in final diff — fill-averaging experiment reverted)
- **Files modified outside scope:** NONE (throwaway live harness untracked, deleted before commit)
- **Tests seen failing first** (tests-first commit `9496b9b`): `test_pi_drift_damps_wasapi_fill_sawtooth` FAILED with "sawtooth-driven drift must stay well clear of the ±5000 ppm clamps, got 2981.818" at original gains (kp 2.5e-5, α 0.35). Final bound in the test is < 1000 ppm (Nyquist-locked alternating fill is a worst case; the live criterion below is reported separately and not relaxed silently).
- **Retune (final):** `kp` 2.5e-5 → **1.2e-5**, smoothing α 0.35 → **0.15**, `ki` unchanged (1.5e-6), ±5000 ppm clamp unchanged.
- **Experiments measured and rejected:**
  - kp 5e-6 / α 0.08: sawtooth passes, but simulated ±150 ppm soak FAILS (fill error 3.958 ms > 2.0 ms bound) — ratio sits in rubato's 32-frame quantization dead-zone without P-term dither.
  - kp 1.2e-5 / α 0.15 + 48-frame P deadband: sawtooth passes, sim FAILS (3.396 ms) — same dither starvation.
  - kp 8e-6 / α 0.15: sim FAILS (3.292 ms) and live drift limit-cycles worse (max 4893 ppm) — softer loop, larger excursions.
- **Live re-verification (release, real `CpalAudioBackend`, headset mic → CABLE Input, 15 s):** 0 XRuns throughout; drift −5000 ppm during t=1–2 s startup ramp, then mostly within ±600 ppm for t=6–14 s (349…574 ppm samples) with transients at t=4 (+3295 ppm) and t=15 (+1398 ppm). **Deviation:** strict "≤500 ppm after 3 s warm-up" criterion NOT met — residual swing is fill-phase sampling against the 480-frame WASAPI sawtooth. Proper fix is a frame-count-rate skew estimator (feedforward), drafted as follow-up `TASK-032`; it needs its own design + simulated/live criteria and is intentionally not bolted onto this retune.
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -j 2 --workspace --all-targets -- -D warnings` → exit 0
  - `cargo test -j 2 --workspace` → exit 0 (incl. new sawtooth test, `drift_stability` ±150 ppm soaks, `test_render_pop_*`)
  - `bash .specs/tools/specs.sh scope TASK-031 main` / `check --strict` → recorded at merge
- **Rules & invariants:** `CR-004` clamp (±0.5%) and integral steady-state accuracy unchanged; simulated `NFR-002` criteria remain the regression guard and stay green.
- **Spec impact:** none (tuning within `TASK-012`/`CR-004` design).
