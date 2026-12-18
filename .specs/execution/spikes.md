---
tier: 5
role: spike-plan-and-results
depends-on: foundation/risks.md · foundation/assumptions.md · foundation/research.md · architecture/system_design.md
feeds-into: state/decisions_log.md · execution/milestones.md · foundation/risks.md
owner: architect plans · architect or builder executes · AI appends results
format: results are append-only
updated: 2026-12-18
---

# Spikes

> AI instruction: A spike is a **time-boxed experiment** that answers one question about a high-uncertainty item. Pass criteria are written before execution. Spike scratch code lives outside the repository (`%LOCALAPPDATA%\Temp\opencode\spikes\`) or on throwaway `spike/SPK-NNN` branches — never merged directly into `main`.

---

## Planned and completed spikes

### SPK-001: Can `DeepFilterNet3_ll_onnx` (`Max` profile) run in 100% Pure Rust on `tract-onnx 0.23.11` + `realfft 3.5.1` at single-channel RTF ≤ 0.20 and algorithmic latency ≤ 20 ms with zero per-frame allocations?
Status: planned (P5 static manifest audit complete; runtime CPU benchmark gated on `rustup 1.87+` prior to `TASK-007`)
Why: `R-003`, `A-003`, `ADR-003`, `NFR-001`, `NFR-004`, `NFR-006`
Method:
1. *(Completed in P5 static audit, 2026-12-18):* Inspected `Rikorose/DeepFilterNet/main/libDF/Cargo.toml` — confirmed upstream ships a dedicated low-latency `DeepFilterNet3_ll_onnx` model (`default-model-ll`, `MIT/Apache-2.0`) alongside standard `DeepFilterNet3`, eliminating multi-frame lookahead penalty while using `tract-onnx` + `realfft`.
2. *(Runtime execution box in scratch dir before `TASK-007`):* Load `enc.onnx`, `erb_dec.onnx`, and `df_dec.onnx` from `DeepFilterNet3_ll_onnx.tar.gz` into `tract-onnx 0.23.11` typed runnable plans with pre-allocated state tensors; run 1,000 frames (`10 s` @ `48 kHz`) in `--release` under `CountingAlloc` and measure wall-clock RTF and noise attenuation (`dB`).
Box: 3 hours, $0
Pass criteria: `0` heap allocations after warm-up, single-channel `RTF ≤ 0.20`, algorithmic delay `≤ 20.0 ms`, and `≥ 18.0 dB` noise floor attenuation on noisy speech WAV.
Owner: `noisex-dsp` builder / architect
Result: Upstream `P5` manifest audit confirmed `DeepFilterNet3_ll_onnx` availability (`2026-12-18`); host machine currently lacks `rustc`/`cargo` (`rustup` bootstrap tracked in `TASK-001`), so live CPU benchmark executes immediately after `TASK-001` toolchain verification.
Outcome: static-audit-confirmed; runtime-gate-pending (`TASK-007`)
Follow-up: Recorded `ADR-006` selecting `DeepFilterNet3_ll_onnx` weights for `Max` profile.

---

### SPK-002: Does `cpal 0.18.2` WASAPI Shared Mode with `BufferSize::Fixed(192)` (`4.0 ms`) + `rubato 5.1.1` PI drift controller keep end-to-end latency ≤ 35.0 ms and ring-buffer fill within ±2.0 ms at ±150 ppm clock skew?
Status: planned (P5 static manifest audit complete; live Windows WASAPI loopback gated on `rustup 1.87+` prior to `TASK-011`)
Why: `R-001`, `R-007`, `A-004`, `ADR-004`, `NFR-001`, `NFR-002`
Method:
1. *(Completed in P5 static audit, 2026-12-18):* Inspected `RustAudio/cpal` and `HEnquist/rubato` (`5.1.1`) manifests — confirmed `rubato 5.1.1` requires `rust-version = "1.87"` (updated workspace MSRV in `ADR-006`) and `cpal` exposes `realtime` (`audio_thread_priority`) + fixed buffer requests on WASAPI.
2. *(Runtime execution box in scratch dir before `TASK-011`):* Open physical mic + VB-Cable Input via `cpal` WASAPI requesting `192` frames (`4.0 ms` @ 48 kHz); log actual negotiated WASAPI period; run synthetic `+150 ppm` input / `0 ppm` output streams through `rtrb 0.4.1` + `rubato 5.1.1` PI controller (`CR-004`) for `60` simulated minutes (`6` wall-clock minutes at `10x`).
Box: 2.5 hours, $0
Pass criteria: Negotiated WASAPI capture+render periods allow `CR-005` total latency `≤ 25.0 ms` (`Eco`) and `≤ 35.0 ms` (`Max`) (if `cpal` falls back to `10 ms` default shared periods, invoke `IAudioClient3::InitializeSharedAudioStream` via `windows-rs`), and `±150 ppm` drift stays within `±2.0 ms` with `0` XRuns.
Owner: `noisex-audio` builder
Result: `P5` static audit caught `rubato 5.1.1` MSRV `1.87` requirement (`2026-12-18`); live WASAPI period measurement scheduled immediately after `TASK-001`.
Outcome: static-audit-confirmed; runtime-gate-pending (`TASK-011`)
Follow-up: If `cpal` `BufferSize::Fixed(192)` is ignored on specific WDM drivers, `noisex-audio::cpal_backend` falls back to `IAudioClient3` low-latency shared initialization inside `noisex-audio` without changing any Tier 3 contract.

---

### SPK-003: Does Cargo `--features noisex-audio/asio` compile cleanly when `CPAL_ASIO_DIR` is set while default builds succeed without the Steinberg ASIO SDK?
Status: planned (P5 feature isolation verified; SDK compile check runs prior to `TASK-011`)
Why: `R-004`, `A-005`, `ADR-004`, `ISSUE-002`
Method:
1. *(Completed in P5 static audit, 2026-12-18):* Verified `cpal` gates `asio-sys` (and LLVM/Clang bindgen) strictly behind the optional `asio` Cargo feature (`default = []`).
2. *(Runtime execution box):* Run `cargo check --workspace` *without* `CPAL_ASIO_DIR` set (must pass `0` errors), then run `cargo check --workspace --features noisex-audio/asio` with `CPAL_ASIO_DIR` set on an ASIO-equipped machine, and verify opening 1 ASIO input + 1 WASAPI VB-Cable output in the same process.
Box: 1.5 hours, $0
Pass criteria: Default `cargo test --workspace` succeeds on clean Windows CI with zero ASIO SDK installed; `--features noisex-audio/asio` enumerates ASIO channels and streams simultaneously alongside a `Wasapi` render stream.
Owner: `noisex-audio` builder
Result: Feature isolation confirmed in `cpal` manifest (`2026-12-18`).
Outcome: static-audit-confirmed; runtime-gate-pending (`TASK-011`)
Follow-up: `A-005` closed as confirmed at Gate G2 (`ADR-006`).

---

## Rules

1. One question per spike.
2. Never commit spike scratch binaries into `main`; keep throwaway experiments in `%LOCALAPPDATA%\Temp\opencode\spikes\`.
3. Emit `SPIKE_RESULT` in the session message stream upon runtime benchmark completion and update `foundation/risks.md` / `foundation/assumptions.md`.
4. If any runtime spike breaches its pass criteria, halt dependent feature tasks and apply the pre-planned fallback documented in `ADR-003` / `ADR-004`.
