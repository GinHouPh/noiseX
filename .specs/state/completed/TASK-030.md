---
task: TASK-030
session: gm-20261218-132000
completed_at: 2026-12-23T17:40:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-030
- **Files modified (within scope):** `crates/noisex-core/src/pipeline.rs` (only)
- **Files modified outside scope:** NONE at merge (`specs.sh scope TASK-030 main` re-checked before merge; throwaway live harness was untracked and deleted, never committed)
- **Tests seen failing first** (tests-first commit `be99551`): `test_render_pop_mono_to_stereo_consumes_full_frames`, `test_render_pop_stereo_to_mono_consumes_exact_frames`, `test_render_pop_equal_channels_passthrough` — compile-failed with `E0425 cannot find function pop_render_samples` (exit 101) before the helper existed.
- **Defect (found by first live-device UAT, VB-Cable installed 2026-12-23):** the render callback's channel-conversion branches popped DSP-count samples from the device-channel output ring. Mono DSP → stereo device popped 480 samples instead of 960 per WASAPI period → ring pinned at 7952/8192 frames, every worker push truncated (+~100 XRuns/s), PI saturated at +5000 ppm, telemetry latency ~196 ms. Stereo→mono mirrored. `MockAudioBackend` cannot catch this (its sink bypasses the callback conversion branch).
- **Fix:** extracted `pop_render_samples` (device-sample pop sizes: equal=direct, mono→stereo=`frames × 2`, stereo→mono=direct mono) and raised ring midpoint / PI target 240 → 720 frames (must exceed one 480-frame WASAPI period; cushions callback jitter). Reverted during development: 200 ms fill-averaging experiment (no measurable benefit).
- **Live re-verification (release build, real `CpalAudioBackend`, headset mic → CABLE Input; CABLE Output → headset):**
  - Before: TX 537 XRuns/6 s, RX 228/4 s, drift pinned +5000 ppm, latency 195.7/205.7 ms.
  - After: **TX 0 XRuns over 15 s soak**, **RX 0 XRuns over 4 s**, latency 40–60 ms telemetry, status `Running`, validation `Valid`; Max hot-swap + Bypass on/off transitions verified live; single-cable `Bidirectional` correctly rejected (`ErrSingleCableBidirectional`, TX keeps running).
  - **Deviation:** drift criterion (±500 ppm steady) NOT met — the PI loop is no longer permanently saturated and traverses zero, but oscillates transiently toward the ±5000 ppm clamps because instantaneous fill sawtooths ±480 frames per WASAPI period against `kp`. Follow-up: `TASK-031` (PI damping / gain retune, scope includes `noisex-audio/src/resampler.rs`).
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -j 2 --workspace --all-targets -- -D warnings` → exit 0
  - `cargo test -j 2 --workspace` → exit 0 (incl. 3 new `test_render_pop_*` and existing `drift_stability` ±150 ppm simulated soaks)
  - `cargo deny check advisories bans licenses sources` → all ok
  - live harness: `cargo test --release -p noisex-core --test live_vbcable_uat_throwaway` → PASS (12.2 s / 21.2 s runs; harness deleted after use, telemetry only — no live PCM to disk per `DR-006`)
- **Rules & invariants:** `DR-005` preserved (callback still wait-free push/pop only; helper is allocation-free). Equal-channel paths byte-identical. No DSP/ring/resampler changes beyond pipeline targets.
- **UAT coverage gained:** UAT-02 engine path (physical mic → noiseX → CABLE Input), UAT-03 part 1 (single-cable bidirectional blocked live). Remaining human UAT: in-call listening (UAT-02 full), 2-cable 60-min soak (UAT-03 — second capture endpoint absent on this host; detector groups all `VB-Audio Virtual Cable` names as `vb-cable-default`), UAT-04 ASIO/mono-stereo listening, UAT-05 physical unplug.
- **Spec impact:** none (bug fix within `TASK-013` contracts; no CR needed).
