---
tier: 1
role: business-invariants
depends-on: foundation/brief.md · foundation/glossary.md · domain/user_stories.md
feeds-into: architecture/system_design.md · contracts/api_contracts.md · implementation/backend_guide.md · implementation/testing_strategy.md
owner: AI-generated · human-reviewed (mandatory before coding)
updated: 2026-12-18
---

# Domain rules

> AI instruction: These rules must NEVER be violated by generated code. Before writing
> any business logic, check this file. Each rule has a severity — HARD rules cause a
> generation halt if violated; SOFT rules emit a warning comment in generated code.
> Do not derive rules not supported by `brief.md` or `user_stories.md`.

---

## Entity & routing invariants

### DR-001: Bidirectional Dual-Cable Isolation
**Severity:** HARD
**Rule:** In `Bidirectional` Pipeline Mode, Outbound Pipeline (TX) output Audio Endpoint and Inbound Pipeline (RX) input Audio Endpoint must never belong to the same Virtual Audio Cable loopback pair (returning `invalid_single_cable_bidirectional`).
**Rationale:** Sharing a single Virtual Audio Cable simultaneously for TX render and RX capture mixes outbound microphone speech with incoming caller audio into an immediate acoustic feedback loop.
**Enforced at:** `noisex-core::routing::RoutingValidator` (pre-start and hot-config validation)
**Test:** `US-006` (`test_dr001_blocks_single_cable_bidirectional`)

---

### DR-002: Single-Pipeline & Mic Monitor Loopback Prevention
**Severity:** HARD
**Rule:** Neither Outbound Pipeline (TX), Inbound Pipeline (RX), nor active `Mic Monitor` may route a capture Audio Endpoint into its own paired loopback render Audio Endpoint, nor may `Mic Monitor` render into any Virtual Audio Cable currently captured by an active pipeline (returning `invalid_feedback_loop`).
**Rationale:** Routing any capture device directly or via `Mic Monitor` back into an active capture path produces positive-feedback howling.
**Enforced at:** `noisex-core::routing::RoutingValidator` + `MicMonitorController`
**Test:** `US-006`, `US-008` (`test_dr002_blocks_self_and_monitor_loopback`)

---

### DR-003: Single-ASIO-Driver Process Exclusivity
**Severity:** HARD
**Rule:** Across all simultaneously active Audio Endpoints (`TX`, `RX`, and `Mic Monitor`), at most one distinct ASIO driver identifier may be selected under the `Asio` Audio Host Backend (`invalid_multiple_asio_drivers`); combining one `Asio` driver endpoint with `Wasapi` endpoints is allowed.
**Rationale:** Windows ASIO COM architecture permits only a single active ASIO driver instance per OS process (`cpal` ASIO host limitation).
**Enforced at:** `noisex-core::routing::RoutingValidator`
**Test:** `US-005`, `US-006` (`test_dr003_blocks_two_distinct_asio_drivers`)

---

### DR-004: Mic Monitor Auto-Shutoff Safety
**Severity:** HARD
**Rule:** `Mic Monitor` must automatically transition from `active` to `off` whenever the compact GUI window is hidden/closed to the System Tray Controller OR after `60` seconds of continuous active audition, whichever occurs first.
**Rationale:** Prevents users from joining a live voice call with self-monitoring left on and hearing delayed sidetone echo.
**Enforced at:** `noisex-core::monitor::MicMonitorController` + `noisex-app` window close/hide handler
**Test:** `US-008` (`test_dr004_mic_monitor_auto_off_on_hide_and_timeout`)

---

### DR-005: Real-Time Audio Thread Zero-Allocation & Zero-Lock Invariant
**Severity:** HARD
**Rule:** Capture/render audio callbacks (`cpal`) and MMCSS DSP worker frame loops must never allocate or deallocate heap memory (`Box`, `Vec::push` growth, `String`), acquire blocking locks (`Mutex`, `RwLock`), perform file/network/stdout I/O, or panic on audio samples.
**Rationale:** Any allocator contention, syscall, or mutex priority inversion inside a `2.5–10 ms` real-time callback causes audible XRun glitches during voice calls.
**Enforced at:** `noisex-dsp` and `noisex-audio` (pre-allocated scratch buffers, `rtrb` wait-free queues, `core::sync::atomic` parameters, `assert_no_alloc` debug harness in tests)
**Test:** `US-001`, `US-003` (`test_dr005_zero_heap_alloc_on_dsp_and_resampler_hot_path`)

---

### DR-006: Volatile-Only Live Voice Privacy
**Severity:** HARD
**Rule:** `noisex-app` and `noisex-core` must never write live captured or processed voice PCM audio to disk or open any network socket; WAV file persistence is restricted exclusively to explicit user-invoked `noisex-cli process` invocations.
**Rationale:** Enforces two-party call-recording privacy compliance and the 100% offline product guarantee.
**Enforced at:** `noisex-core`, `noisex-audio`, `noisex-app`, and CI static forbidden-dependency check (no HTTP/socket crates in workspace)
**Test:** `US-009`, `US-010` (`test_dr006_no_network_or_wav_writes_in_engine_core`)

---

### DR-007: DSP Parameter Clamping, Denormal Flushing & Finite Sample Bound
**Severity:** HARD
**Rule:** Every DSP parameter must be sanitized to finite bounds (`Suppression Strength` ∈ `[0.0, 1.0]` default `0.85`; `VAD Noise Gate` threshold ∈ `[-70.0, -20.0] dBFS` default `-50.0 dBFS`; `High-Pass Cutoff` ∈ `[60.0, 120.0] Hz` default `80.0 Hz`; `Soft Limiter Ceiling` ∈ `[-6.0, -0.1] dBFS` default `-0.5 dBFS`), subnormal floats (`|x| < 1e-30`) flushed to `0.0`, and every output PCM sample guaranteed finite (`!is_nan() && !is_infinite()`) with peak amplitude `≤ -0.1 dBFS` (`|x| ≤ 0.98855`).
**Rationale:** Corrupted config values, `NaN` propagation inside IIR biquads/RNNs, or x86 denormal slowdowns can blow out user eardrums with full-scale white noise or spike CPU 10×.
**Enforced at:** `noisex-core::config` (validation/clamping) + `noisex-dsp::chain::DspChain` (per-frame sanitizer & Soft Limiter)
**Test:** `US-001`, `US-002` (`test_dr007_parameter_clamping_denormal_and_nan_protection`)

---

### DR-008: Single-Instance Desktop Process Guard
**Severity:** SOFT
**Rule:** On startup, `noisex-app` must acquire the named Windows mutex `Local\noiseX_SingleInstance_v1`; if already held, it signals the existing instance (`Local\noiseX_ShowWindow_v1` event) to restore its GUI window and exits with status `0`.
**Rationale:** Two concurrent desktop engine instances opening the same ASIO/WASAPI endpoints cause device conflicts and duplicate tray icons.
**Enforced at:** `noisex-app::single_instance`
**Test:** `US-009` (`test_dr008_second_instance_exits_cleanly`)

---

## State transition rules

### `AudioPipeline` state machine (`OutboundTx` and `InboundRx` tracked independently)

```text
stopped              → starting              allowed when: RoutingValidator returns `valid` for active Pipeline Mode
starting             → running               allowed when: Input & Output streams open + MMCSS worker thread spawned
starting             → error                 allowed when: Endpoint open or stream build fails
running              → bypassed              allowed when: User toggles Bypass Mode ON (5 ms linear crossfade)
bypassed             → running               allowed when: User toggles Bypass Mode OFF (5 ms linear crossfade)
running              → degraded_device_lost  allowed when: Stream error callback signals device invalidated/unplugged
bypassed             → degraded_device_lost  allowed when: Stream error callback signals device invalidated/unplugged
degraded_device_lost → starting              allowed when: Hot-plug watcher detects lost Audio Endpoint reconnected (≤ 5 min)
degraded_device_lost → stopped               allowed when: User clicks Stop or 5-minute reconnect window expires
running              → stopped               allowed when: User clicks Stop, changes Pipeline Mode, or Quits app
bypassed             → stopped               allowed when: User clicks Stop, changes Pipeline Mode, or Quits app
error                → starting              allowed when: User reconfigures valid endpoints and clicks Start/Retry
error                → stopped               allowed when: User dismisses error / resets pipeline
stopped              → bypassed              FORBIDDEN — inactive pipeline cannot enter bypassed state directly
degraded_device_lost → running               FORBIDDEN — must pass through `starting` to re-initialize streams and ring buffers
```

### `MicMonitor` state machine

```text
off    → active   allowed when: TX input valid AND Monitor playback endpoint passes DR-002/DR-003 AND GUI window is visible
active → off      allowed when: User clicks Stop Test, GUI window hides/closes to tray (DR-004), 60s timer expires (DR-004), or stream errors
```

---

## Calculation rules

### CR-001: Stereo-to-Mono Linear Downmix (`MonoCentered` RX & Multi-Channel Mic TX)
**Formula:** `mono[i] = (1.0 / C as f32) * sum_{c=0..C-1}(frame[i][c])` (for stereo `C = 2`: `0.5 * (L + R)`).
**Rounding:** IEEE-754 `f32`.
**Edge cases:** If `C == 0`, return `0.0` without dividing. For `MonoCentered` RX render to a 2-channel headphone device, duplicate `out_L = processed_mono`, `out_R = processed_mono`.

### CR-002: RMS & Peak Audio Level (`dBFS`)
**Formula:** `rms_dbfs = 20.0 * log10(max(sqrt((1.0 / N) * sum(x[i]^2)), 1.584893e-5))` where `1.584893e-5` corresponds to a `-96.0 dBFS` silence floor; `attenuation_db = max(0.0, input_rms_dbfs - output_rms_dbfs)` during active denoising frames.
**Rounding:** Display rounded to `1` decimal place in CLI and `0.5 dB` smooth ballistic decay (`200 ms` release) in `egui` meters.
**Edge cases:** When `N == 0` or all samples are `0.0`, return `-96.0 dBFS` (never `-Inf` or `NaN`).

### CR-003: Lookahead-Aligned Wet/Dry Suppression Strength Blend
**Formula:** `blended[i] = strength * denoised[i] + (1.0 - strength) * dry_delay_line[i]`, where `dry_delay_line` delays the post-HPF dry signal by the exact algorithmic lookahead samples of the active `DenoiserProfile` (`0` or `480` samples as reported by `DenoiserStage::latency_samples()`).
**Rounding:** IEEE-754 `f32`, `strength` clamped to `[0.0, 1.0]`.
**Edge cases:** Delay alignment is mandatory; blending unaligned dry and neural-processed audio causes phase comb-filtering. At `strength == 1.0`, output equals `denoised[i]`; at `strength == 0.0`, output equals `dry_delay_line[i]`.

### CR-004: Adaptive Clock-Drift Resampling Ratio (PI Controller)
**Formula:** `fill_error_frames = current_ring_frames - target_ring_frames`; `adj = clamp(Kp * fill_error_frames + Ki * integral_error, -0.005, +0.005)`; `effective_ratio = (48_000.0 / input_sample_rate) * (1.0 - adj)` on input resampler (or `(output_sample_rate / 48_000.0) * (1.0 + adj)` on output resampler), with `Kp = 1.0e-6`, `Ki = 1.0e-8` updated once per `20 ms` control tick and anti-windup clamp on `integral_error`.
**Rounding:** `f64` control accumulator passed to `rubato::Resampler::set_resample_ratio_relative`.
**Edge cases:** Ratio excursion is hard-clamped to `±0.5%` (`±5000 ppm`, `< 9` cents pitch shift—completely inaudible on speech) and resets cleanly if the ring buffer undergoes a hard reset after `degraded_device_lost`.

### CR-005: End-to-End Estimated Pipeline Latency (`ms`)
**Formula:** `latency_ms = ((input_buffer_frames / input_sr) + (input_ring_frames / 48_000.0) + (dsp_frame_and_lookahead_samples / 48_000.0) + (output_ring_frames / 48_000.0) + (output_buffer_frames / output_sr)) * 1000.0`.
**Rounding:** Reported as `f32` rounded to `0.1 ms`.
**Edge cases:** If pipeline status is not `running` or `bypassed`, report `0.0 ms`.

---

## Cross-entity rules

### DR-009: Independent Pipeline Fault Containment
**Severity:** HARD
**Rule:** In `Bidirectional` Pipeline Mode, a stream failure, device disconnect (`degraded_device_lost`), or mode downgrade on Inbound Pipeline (RX) must never stop, lock, or cause an XRun on Outbound Pipeline (TX), and vice versa.
**Rationale:** Losing headphone playback mid-meeting must not mute the user's microphone to other call participants.
**Enforced at:** `noisex-core::engine::EngineController` (separate SPSC rings, separate MMCSS worker threads, separate stream handles per `PipelineId`)
**Test:** `US-003`, `US-007` (`test_dr009_rx_fault_does_not_interrupt_tx`)

---

### DR-010: TX Mute Silences TX Output Only
**Severity:** HARD
**Rule:** `EngineHandle::set_tx_mute(true)` renders digital silence on the OutboundTx output (overriding both denoised and bypassed-dry audio) while TX stays `running`/`bypassed`; InboundRx audio is unaffected. TX Mute is toggled wait-free via the DSP atomics (`DR-005`) and never stops the Mic Monitor path or RX pipeline.
**Rationale:** Mid-call self-mute must be instant and must not drop the peer's audio or the pipeline state needed to unmute cleanly.
**Enforced at:** `noisex-core::engine::EngineHandle::set_tx_mute` + `noisex-dsp` atomics + `AudioPipeline` TX render (`zero` fill when muted)
**Test:** `US-011` (`test_dr010_tx_mute_silences_tx_output_rx_unaffected`)

---

### DR-011: Login Auto-Launch Is Opt-In, HKCU-Only, and Minimized
**Severity:** SOFT
**Rule:** The **Start with Windows** setting writes only `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` = `"<exe>" --minimized` (never `HKLM`, never a scheduled task/service), only after explicit user toggle; `--minimized` starts hidden-to-tray and starts pipelines only when `auto_start_pipelines = true`.
**Rationale:** Per-user opt-in launch respects enterprise policy and avoids surprising audio devices starting before the user logs in interactively.
**Enforced at:** `noisex-app::startup` (registry toggle + `--minimized` arg parse in `main`) / `AppConfig::launch_at_login`
**Test:** `US-012` (`test_dr011_login_launch_registers_hkcu_run_minimized_and_starts_hidden`)
