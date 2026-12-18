---
tier: 1
role: workflows-state-machines-and-error-catalog
depends-on: domain/user_stories.md · domain/domain_rules.md · foundation/glossary.md
feeds-into: architecture/data_model.md · contracts/api_contracts.md · implementation/backend_guide.md · implementation/testing_strategy.md
owner: AI-generated in P3 · human-reviewed
sync-rule: If a state or transition changes, regenerate data_model.md status fields, api_contracts.md error codes, and the affected tests.
updated: 2026-12-18
---

# Workflows, state machines & error catalog

> AI instruction: Define every entity or process whose behavior depends on state as an explicit state machine. A transition not listed here is **forbidden**. Use only terms and status values from `foundation/glossary.md`.

---

## State machines

### WF-001: `AudioPipeline` lifecycle (`OutboundTx` & `InboundRx`)
Governs: `US-002` · `US-003` · `US-006` · `US-007` · `DR-001` · `DR-002` · `DR-003` · `DR-009`
States: `stopped` · `starting` · `running` · `bypassed` · `degraded_device_lost` · `error`

| From | Event / action | Guard (rule) | To | Side effects | Allowed roles |
|---|---|---|---|---|---|
| `stopped` | `StartPipeline` | `RoutingValidator == valid` (`DR-001`..`DR-003`) | `starting` | Pre-allocate ring buffers, resamplers, and `Eco`/`Max` DSP scratch buffers | Voice Call User, Power Audio User |
| `starting` | `StreamsOpened` | Input & Output streams + MMCSS worker live | `running` | Reset `xrun_count = 0`; update tray tooltip & status badge | Engine internal |
| `starting` | `StreamOpenFailed` | Driver / COM error | `error` | Release partial stream handles; emit `ERR_ENDPOINT_OPEN_FAILED` | Engine internal |
| `running` | `SetBypass(true)` | — | `bypassed` | Trigger `5 ms` linear dry crossfade via atomic flag | Voice Call User, Power Audio User |
| `bypassed` | `SetBypass(false)` | — | `running` | Trigger `5 ms` linear wet crossfade via atomic flag | Voice Call User, Power Audio User |
| `running` | `DeviceInvalidated` | Windows unplug / stream error (`DR-009`) | `degraded_device_lost` | Drop dead stream handles; start `2 s` reconnect poll (`5 min` cap); update tray badge | Engine internal |
| `bypassed` | `DeviceInvalidated` | Windows unplug / stream error (`DR-009`) | `degraded_device_lost` | Drop dead stream handles; start `2 s` reconnect poll (`5 min` cap) | Engine internal |
| `degraded_device_lost` | `EndpointReconnected` | Matching ID or display name found within `5 min` | `starting` | Re-open streams and re-center drift ring buffers | Engine internal |
| `degraded_device_lost` | `StopPipeline` or `ReconnectTimeout` | Manual stop or `5 min` elapsed | `stopped` | Cancel reconnect watcher; clear active meters to `-96.0 dBFS` | Voice Call User, Engine internal |
| `running` | `StopPipeline` | Manual stop, mode switch, or app quit | `stopped` | Join MMCSS worker (`AvRevertMmThreadCharacteristics`), close streams | Voice Call User, Power Audio User |
| `bypassed` | `StopPipeline` | Manual stop, mode switch, or app quit | `stopped` | Join MMCSS worker, close streams | Voice Call User, Power Audio User |
| `error` | `StartPipeline` | `RoutingValidator == valid` | `starting` | Clear last error banner and retry initialization | Voice Call User, Power Audio User |
| `error` | `StopPipeline` | — | `stopped` | Clear error state | Voice Call User, Power Audio User |

**Forbidden transitions:**
- `stopped → bypassed` (`ERR_PIPELINE_NOT_RUNNING`: Bypass Mode can only be toggled on a live pipeline, or pre-saved as a boolean preference that takes effect only after `starting → running`).
- `degraded_device_lost → running` directly without `starting` (must re-negotiate device sample rate and reset SPSC ring buffers).

---

### WF-002: `MicMonitor` (`"Hear Myself"`) lifecycle
Governs: `US-008` · `DR-002` · `DR-003` · `DR-004`
States: `off` · `active`

| From | Event / action | Guard (rule) | To | Side effects | Allowed roles |
|---|---|---|---|---|---|
| `off` | `EnableMicMonitor` | GUI window visible AND TX mic valid AND Monitor render device passes `DR-002`/`DR-003` | `active` | Start TX capture + DSP if `stopped`; open monitor tee ring buffer to physical headphones; start `60 s` countdown timer | Voice Call User, Power Audio User |
| `active` | `DisableMicMonitor` | Manual click `"Stop Test"` | `off` | Close monitor playback stream; stop temporary TX stream if engine was `stopped` prior to test | Voice Call User, Power Audio User |
| `active` | `WindowHiddenToTray` | `DR-004` mandatory safety rule | `off` | Immediately close monitor playback stream so no echo persists in background | Engine / UI internal |
| `active` | `MonitorTimeout60s` | `DR-004` 60-second cap reached | `off` | Close monitor playback stream; show info banner `"Mic test auto-stopped after 60s"` | Engine internal |
| `active` | `MonitorStreamError` | Monitor device unplugged / locked | `off` | Close monitor playback stream; emit non-fatal `ERR_MONITOR_OPEN_FAILED` without stopping active TX Virtual Audio Cable stream | Engine internal |

**Forbidden transitions:**
- `off → active` while GUI window is hidden in the system tray (`ERR_MONITOR_REQUIRES_VISIBLE_UI`).

---

## Workflows

### WF-003: Hot Pipeline Mode & Profile Reconfiguration
1. User changes `PipelineMode` (`OutboundOnly` ↔ `InboundOnly` ↔ `Bidirectional`), `DenoiserProfile` (`Eco` ↔ `Max`), or `RxChannelMode` (`MonoCentered` ↔ `DualStereo`).
2. `EngineController` runs `RoutingValidator` against the proposed full configuration (`DR-001`, `DR-002`, `DR-003`).
3. If validation fails, `EngineController` rejects the transition with the specific `RoutingValidation` code while leaving any currently running valid pipeline untouched (`US-006` Edge case).
4. If validation passes:
   - Continuous parameters (`Suppression Strength`, `VAD Gate Threshold`, `HPF Enabled`, `Bypass`) update **in-place** via wait-free atomics (`0 ms` stream interruption).
   - `DenoiserProfile` switch (`Eco` ↔ `Max`) swaps between pre-allocated `Eco` and `Max` stage instances on the DSP worker thread at the next frame boundary (`≤ 20 ms`, `0` endpoint drops).
   - `PipelineMode` downgrade (e.g., `Bidirectional` → `OutboundOnly`) stops only `InboundRx` while `OutboundTx` keeps streaming with `0` XRuns (`US-003` Edge case).
5. `ConfigStore` schedules a `500 ms` debounced atomic save to `%APPDATA%\noiseX\config.toml`.

### WF-004: First-Run & Corrupt Configuration Startup
1. `noisex-app` checks `Local\noiseX_SingleInstance_v1` mutex (`DR-008`).
2. `ConfigStore` reads `%APPDATA%\noiseX\config.toml`:
   - **File absent (first run):** Enumerate `Wasapi` endpoints; pre-select Windows default capture physical mic for TX Input, first detected Virtual Audio Cable render endpoint for TX Output (if installed), and Windows default physical headphones for RX Output / Mic Monitor; write clean `config.toml`.
   - **File corrupt (invalid TOML):** Copy corrupt file to `%APPDATA%\noiseX\config.toml.bak`, load safe defaults (`stopped`), and emit `ERR_CONFIG_CORRUPT` warning banner (`US-009`).
   - **Out-of-range numeric fields:** Clamp per `DR-007` and emit structured `WARN` log.

---

## Error and exception catalog

Business and runtime failures mapped 1-to-1 to `EngineErrorCode` in `contracts/api_contracts.md`.

| Code | Situation | Rule | User-facing message | Retryable? |
|---|---|---|---|---|
| `ERR_MISSING_DEVICE` | Required input or output Audio Endpoint for selected `PipelineMode` is unset or not found | `WF-001` | "Select both an input and output audio device for the active pipeline." | Yes (after selecting device) |
| `ERR_SINGLE_CABLE_BIDIRECTIONAL` | `Bidirectional` mode points TX output and RX input at the same Virtual Audio Cable | `DR-001` | "Bidirectional mode requires two separate virtual cables (for example VB-Cable A and VB-Cable B) to prevent a feedback loop." | Yes (after choosing a second cable) |
| `ERR_FEEDBACK_LOOP` | Pipeline input/output or `Mic Monitor` targets an active capture loopback pair | `DR-002` | "Selected output loops back into an active input device and was blocked to prevent audio feedback." | Yes (after selecting non-looping device) |
| `ERR_MULTIPLE_ASIO_DRIVERS` | Two distinct ASIO drivers selected simultaneously across endpoints | `DR-003` | "Windows ASIO allows only one ASIO driver at a time. Pair your ASIO device with a WASAPI virtual cable, or select channels on the same ASIO interface." | Yes (after changing host/device) |
| `ERR_ASIO_UNAVAILABLE` | `Asio` host requested when built without `--features asio` or zero ASIO drivers installed | `US-005` | "ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support)." | No (use WASAPI or install ASIO driver) |
| `ERR_ENDPOINT_OPEN_FAILED` | Windows WASAPI/ASIO refuses to open endpoint (e.g., locked in Exclusive Mode by another app) | `WF-001` | "Could not open audio device (it may be locked in exclusive mode by another application)." | Yes |
| `ERR_DEVICE_LOST` | Active USB/Bluetooth endpoint disconnected mid-call | `DR-009` | "Audio device disconnected — waiting to auto-reconnect when plugged back in." | Auto-retries every `2 s` for `5 min` |
| `ERR_MONITOR_OPEN_FAILED` | `Mic Monitor` headphone device failed to open | `WF-002` | "Could not start Mic Test on the selected playback device." | Yes |
| `ERR_MONITOR_REQUIRES_VISIBLE_UI` | Attempt to enable `Mic Monitor` while GUI is hidden to tray | `DR-004` | "Open the noiseX window to run Mic Test." | Yes |
| `ERR_PIPELINE_NOT_RUNNING` | Attempt to toggle `Bypass Mode` while all pipelines are `stopped` | `WF-001` | "Start an audio pipeline before toggling Bypass Mode." | Yes (after starting engine) |
| `ERR_CONFIG_CORRUPT` | `config.toml` failed TOML parsing at startup | `WF-004` | "Saved settings were corrupted and backed up to config.toml.bak; defaults restored." | Auto-recovered |
| `ERR_CLI_IO` | `noisex-cli` cannot read input path or write output path | `US-010` | "File I/O error: check that the input path exists and output directory is writable." | No (exit code `2`) |
| `ERR_INVALID_WAV` | Corrupt or unsupported non-PCM WAV header passed to `noisex-cli` | `US-010` | "Unsupported or corrupted WAV file (expected 16/24/32-bit PCM or 32-bit float WAV)." | No (exit code `2`) |

---

## Data flows (imports, exports, migrations)

| Flow | Source → destination | Format | Validation | Failure handling |
|---|---|---|---|---|
| Settings persistence | `AppConfig` struct ↔ `%APPDATA%\noiseX\config.toml` | UTF-8 TOML (`schema_version = 1`) | `serde` schema + `DR-007` numeric clamping | Corrupt file moved to `config.toml.bak` + safe defaults (`WF-004`) |
| Offline WAV verification | Input `.wav` → `noisex-cli process` → Output `.wav` | RIFF WAV (`16/24/32-bit int` or `32-bit float`, mono/stereo) | `hound::WavReader` header validation + `DR-007` finite sample check | Return `ERR_INVALID_WAV` / `ERR_CLI_IO` on `stderr`, exit `2` |
| Diagnostic log rotation | `tracing` events → `%LOCALAPPDATA%\noiseX\logs\noisex.log` | Structured UTF-8 JSON/compact lines (max 3 files × 5 MB) | Never logs raw audio samples (`DR-006`) | Non-blocking drop on log channel full; never stalls audio threads |

---

## Feature specifications (complex features)

### Real-Time Dual-Clock Bridging & Adaptive Drift Control (`CAP-002`)
- **Problem:** Input Audio Endpoint (e.g., USB mic @ `44,100 Hz` crystal A) and Output Audio Endpoint (e.g., VB-Cable @ `48,000 Hz` OS clock B) produce and consume samples asynchronously on separate OS threads with arbitrary callback chunk sizes (`64`–`512` frames).
- **Pipeline Data Path:**
  1. **Capture Callback (`cpal` Input Thread):** De-interleaves/downmixes (if `MonoCentered` or mono TX) and pushes raw `f32` samples into `input_ring` (`rtrb::Producer<f32>`, capacity `8192` samples/channel). Never blocks; if full, increments atomic `xrun_count` (`overrun`) and drops oldest/excess frames cleanly.
  2. **MMCSS DSP Worker Thread:** Waits on a lightweight wake signal triggered immediately by the capture callback (`input_ring` steady-state queue `~0 ms`). Pulls chunks from `input_ring`, runs `AdaptiveResampler` (`rubato`, input SR → `48,000 Hz` with dynamic ratio from `CR-004` targeting `output_ring` midpoint of `5.0 ms` = `240` frames), accumulates exact DSP frames (`480` samples = `10.0 ms` hop + `0 ms` lookahead for `Eco`, or `480`-sample `10.0 ms` hop + `480`-sample `10.0 ms` STFT lookahead = `20.0 ms` total DSP buffering for `Max`), runs `DspChain` (`80 Hz HPF` → `Neural Denoiser` + `CR-003` wet/dry delay blend → `VAD Gate` → `Soft Limiter`), resamples `48,000 Hz` → output SR, and pushes into `output_ring` (`rtrb::Producer<f32>`). With `192`-frame (`4.0 ms` @ 48 kHz) low-latency WASAPI capture and render periods, total `CR-005` latency sums to `4.0 + 0.0 + 10.0 + 5.0 + 4.0 = 23.0 ms` (`Eco` `≤ 25.0 ms`) and `4.0 + 0.0 + 20.0 + 5.0 + 4.0 = 33.0 ms` (`Max` `≤ 35.0 ms`).
  3. **Render Callback (`cpal` Output Thread):** Pops exact requested frame count from `output_ring` (`rtrb::Consumer<f32>`). If `output_ring` has fewer samples than requested during startup pre-fill or extreme OS stall, fills missing frames with zero-click fade-out silence and increments `xrun_count` (`underrun` after initial pre-fill completes).
