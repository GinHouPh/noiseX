---
tier: 3
role: api-contract
depends-on: architecture/data_model.md · architecture/security_model.md · domain/domain_rules.md
feeds-into: implementation/backend_guide.md · contracts/ui_contracts.md · implementation/testing_strategy.md
owner: AI-generated from data_model.md — never edited directly
sync-rule: If data_model.md changes, regenerate this file. Then regenerate ui_contracts.md.
updated: 2026-12-18
---

# API, Engine & CLI Contracts

> AI instruction: `noiseX` exposes **zero** HTTP/network endpoints (`DR-006`, `NFR-007`). Its contracts consist of:
> 1. **In-Process Rust `EngineController` API (`noisex_core`)** consumed by `noisex-app` (GUI & System Tray) and integration tests.
> 2. **Command-Line Interface (`noisex-cli`)** consumed by power users, CI benchmarks, and automated WAV quality tests.
> 3. **OS / Driver Integration Contracts** wrapped inside `noisex_audio`.
> Every field matches `architecture/data_model.md`; every operation maps to `architecture/security_model.md` (`LocalSession`) and a story in `domain/user_stories.md`.

---

## Conventions

- **In-Process Boundary:** `noisex_core::EngineHandle` (clonable non-blocking handle sending `EngineCommand` over `mpsc::SyncSender` + reading wait-free `EngineTelemetrySnapshot` atomics).
- **Result Envelope:** `Result<T, EngineError>` where `EngineError { pub code: EngineErrorCode, pub message: String }`.
- **CLI Output Format:** Human-readable aligned table by default; strict UTF-8 `application/json` when `--json` flag is passed.
- **Audio Internal Sample Format:** `32-bit IEEE-754 float` (`f32`) normalized `[-1.0, 1.0]` at `48,000 Hz` internal DSP clock.

---

## Standard error codes (`EngineErrorCode`)

Matches `domain/workflows.md` §Error and exception catalog 1-to-1:

| Variant (`EngineErrorCode`) | Wire / JSON string | Domain Rule | Meaning |
|---|---|---|---|
| `ErrMissingDevice` | `ERR_MISSING_DEVICE` | `WF-001` | Required input or output Audio Endpoint is unset or missing |
| `ErrSingleCableBidirectional` | `ERR_SINGLE_CABLE_BIDIRECTIONAL` | `DR-001` | `Bidirectional` TX output and RX input share the same Virtual Audio Cable |
| `ErrFeedbackLoop` | `ERR_FEEDBACK_LOOP` | `DR-002` | Pipeline or `Mic Monitor` routes output into an active capture loopback pair |
| `ErrMultipleAsioDrivers` | `ERR_MULTIPLE_ASIO_DRIVERS` | `DR-003` | More than one distinct ASIO driver selected simultaneously in one process |
| `ErrAsioUnavailable` | `ERR_ASIO_UNAVAILABLE` | `US-005` | `Asio` requested without `--features asio` or with zero ASIO drivers installed |
| `ErrEndpointOpenFailed` | `ERR_ENDPOINT_OPEN_FAILED` | `WF-001` | WASAPI/ASIO driver failed to open stream (e.g. exclusive lock) |
| `ErrDeviceLost` | `ERR_DEVICE_LOST` | `DR-009` | Active endpoint unplugged mid-stream (`degraded_device_lost`) |
| `ErrMonitorOpenFailed` | `ERR_MONITOR_OPEN_FAILED` | `WF-002` | `Mic Monitor` playback headphone stream failed to open |
| `ErrMonitorRequiresVisibleUi` | `ERR_MONITOR_REQUIRES_VISIBLE_UI` | `DR-004` | Cannot start `Mic Monitor` while GUI viewport is hidden in tray |
| `ErrPipelineNotRunning` | `ERR_PIPELINE_NOT_RUNNING` | `WF-001` | Operation requires an active `running` or `bypassed` pipeline |
| `ErrConfigCorrupt` | `ERR_CONFIG_CORRUPT` | `WF-004` | Corrupt `config.toml` backed up to `config.toml.bak` and reset to defaults |
| `ErrCliIo` | `ERR_CLI_IO` | `US-010` | CLI file read/write error or `--input == --output` collision |
| `ErrInvalidWav` | `ERR_INVALID_WAV` | `US-010` | Corrupt or unsupported WAV header |

---

## In-Process `EngineController` Operations (`noisex_core`)

### `list_endpoints` / `refresh_endpoints`
**Description:** Enumerate available Windows capture and render Audio Endpoints across `Wasapi` and (when compiled with `asio`) `Asio`, tagged with Virtual Audio Cable badges.
**Auth:** `LocalSession` (`Voice Call User`, `Power Audio User`)
**Domain rules:** —
**User story:** `US-005`

**Signature:**
```rust
pub fn list_endpoints(&self) -> Vec<AudioEndpointInfo>;
pub fn refresh_endpoints(&self) -> Result<Vec<AudioEndpointInfo>, EngineError>;
```
**Returns:** `Vec<AudioEndpointInfo>` (exact fields from `architecture/data_model.md`).

---

### `start_engine` / `stop_engine`
**Description:** Validate endpoint topology and start or stop active Audio Pipeline(s) according to the current `PipelineMode`.
**Auth:** `LocalSession`
**Domain rules:** `DR-001`, `DR-002`, `DR-003`, `DR-005`, `DR-009`
**User story:** `US-003`, `US-006`

**Signature:**
```rust
pub fn start_engine(&self) -> Result<(), EngineError>;
pub fn stop_engine(&self) -> Result<(), EngineError>;
```
**Errors:**
- `ERR_MISSING_DEVICE` — active pipeline lacks input or output `EndpointRef`
- `ERR_SINGLE_CABLE_BIDIRECTIONAL` — violates `DR-001`
- `ERR_FEEDBACK_LOOP` — violates `DR-002`
- `ERR_MULTIPLE_ASIO_DRIVERS` — violates `DR-003`
- `ERR_ASIO_UNAVAILABLE` — `Asio` host unavailable
- `ERR_ENDPOINT_OPEN_FAILED` — OS audio stream open failed

---

### `set_pipeline_mode`
**Description:** Switch active `PipelineMode` (`OutboundOnly` | `InboundOnly` | `Bidirectional`), hot-starting or stopping only the changed pipeline (`US-003` Edge case).
**Auth:** `LocalSession`
**Domain rules:** `DR-001`, `DR-002`, `DR-003`, `DR-009`
**User story:** `US-003`, `US-006`

**Signature:**
```rust
pub fn set_pipeline_mode(&self, mode: PipelineMode) -> Result<(), EngineError>;
```
**Errors:** Rejects invalid `Bidirectional` switch with `ERR_SINGLE_CABLE_BIDIRECTIONAL` / `ERR_MISSING_DEVICE` while keeping any currently running single pipeline alive (`WF-003`).

---

### `set_pipeline_endpoints`
**Description:** Assign input/output `EndpointRef` and optional `preferred_buffer_frames` for `OutboundTx` or `InboundRx`, hot-reopening only that pipeline if currently running.
**Auth:** `LocalSession`
**Domain rules:** `DR-001`, `DR-002`, `DR-003`, `DR-009`
**User story:** `US-003`, `US-005`, `US-006`

**Signature:**
```rust
pub fn set_pipeline_endpoints(
    &self,
    pipeline_id: PipelineId,
    endpoints: PipelineEndpointConfig,
) -> Result<(), EngineError>;
```

---

### `set_bypass`
**Description:** Toggle click-free `5 ms` crossfaded Bypass Mode (`running` ↔ `bypassed`) across active pipelines from GUI or System Tray Controller.
**Auth:** `LocalSession`
**Domain rules:** `DR-005`
**User story:** `US-002`, `US-008`, `US-009`

**Signature:**
```rust
pub fn set_bypass(&self, bypassed: bool) -> Result<(), EngineError>;
```
**Errors:** `ERR_PIPELINE_NOT_RUNNING` if all pipelines are `stopped`.

---

### `set_tx_mute`
**Description:** Toggle TX Mute (`DR-010`): TX output renders silence while the pipeline keeps running; RX is unaffected. Wait-free atomic toggle (`DR-005`), also driven by the TX Mute global hotkey (`US-011`).
**Auth:** `LocalSession`
**Domain rules:** `DR-005`, `DR-010`
**User story:** `US-011`

**Signature:**
```rust
pub fn set_tx_mute(&self, muted: bool) -> Result<(), EngineError>;
```
**Errors:** `ERR_PIPELINE_NOT_RUNNING` if TX is not live (`running`/`bypassed`/`degraded_device_lost`).

---

### `set_denoiser_profile` & `set_suppression_strength`
**Description:** Hot-swap active neural engine (`Eco` ↔ `Max`) at the next `10 ms` frame boundary and update lookahead-aligned wet/dry `Suppression Strength` (`0.0..=1.0`) wait-free via atomics.
**Auth:** `LocalSession`
**Domain rules:** `DR-005`, `DR-007`, `CR-003`
**User story:** `US-001`

**Signature:**
```rust
pub fn set_denoiser_profile(&self, profile: DenoiserProfile);
pub fn set_suppression_strength(&self, strength: f32); // clamped [0.0, 1.0] per DR-007
```

---

### `set_advanced_dsp`
**Description:** Update High-Pass Filter toggle/cutoff, VAD Noise Gate toggle/threshold, Soft Limiter ceiling, and `RxChannelMode` (`MonoCentered` | `DualStereo`).
**Auth:** `LocalSession` (`Power Audio User` / Advanced Drawer)
**Domain rules:** `DR-005`, `DR-007`, `CR-001`
**User story:** `US-002`, `US-004`

**Signature:**
```rust
pub fn set_advanced_dsp(&self, dsp: DspConfig, rx_mode: RxChannelMode) -> Result<(), EngineError>;
```

---

### `set_mic_monitor` & `notify_ui_visibility`
**Description:** Enable or disable temporary `"Hear Myself"` `Mic Monitor` tee to physical headphones, enforcing `DR-002` loopback guard and `DR-004` auto-shutoff on window hide or `60 s` timeout.
**Auth:** `LocalSession`
**Domain rules:** `DR-002`, `DR-003`, `DR-004`
**User story:** `US-008`

**Signature:**
```rust
pub fn set_mic_monitor(&self, enabled: bool, output_override: Option<EndpointRef>) -> Result<(), EngineError>;
pub fn notify_ui_visibility(&self, visible: bool); // visible == false forces MicMonitor -> off (DR-004)
```
**Errors:** `ERR_FEEDBACK_LOOP`, `ERR_MONITOR_OPEN_FAILED`, `ERR_MONITOR_REQUIRES_VISIBLE_UI`.

---

### `read_telemetry_snapshot` & `current_config`
**Description:** Wait-free snapshot read of live dB meters, attenuation, latency, RTF, drift, XRuns, validation status, and current `AppConfig`.
**Auth:** `LocalSession`
**Domain rules:** `CR-002`, `CR-004`, `CR-005`
**User story:** `US-008`, `US-009`

**Signature:**
```rust
pub fn read_telemetry_snapshot(&self) -> EngineTelemetrySnapshot;
pub fn current_config(&self) -> AppConfig;
```

---

### `load_config` / `save_config`
**Description:** Load/sanitize `AppConfig` from `%APPDATA%\noiseX\config.toml` (with `.bak` recovery on corruption) or flush atomically.
**Auth:** `LocalSession`
**Domain rules:** `DR-007`, `WF-004`, `NFR-009`
**User story:** `US-009`

**Signature:**
```rust
pub fn load_config(path: &Path) -> (AppConfig, Option<EngineError>);
pub fn save_config(path: &Path, config: &AppConfig) -> Result<(), EngineError>;
```

---

## Integrations (external systems & OS boundaries)

| Integration | Direction | Endpoint / API | Payload / Stream format | Auth | Rate limits | Errors and retries | Sandbox / test double |
|---|---|---|---|---|---|---|---|
| Windows WASAPI (`cpal::HostId::Wasapi`) | Capture & Render | `IMMDeviceEnumerator`, `IAudioClient` / `IAudioClient3` | Interleaved `f32` / `i16` PCM @ `44.1–96 kHz` | Local Windows User | Hardware buffer period (`2.6–10 ms`) | `StreamError` → `degraded_device_lost` + `2 s` reconnect poll (`5 min`) | `MockAudioBackend` |
| Windows MMCSS (`Avrt.dll`) | Outbound syscall | `AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut idx)` | Win32 `HANDLE` RAII `MmcssGuard` | Local User Token | 1 call per worker thread spawn | Log `WARN` on `0` handle and continue unboosted | No-op `MmcssGuard` in tests |
| Steinberg ASIO (`#[cfg(feature = "asio")] cpal::HostId::Asio`) | Capture & Render | Vendor ASIO COM DLL | Multi-channel `f32`/`i32` PCM | Local User | Single ASIO driver per process (`DR-003`) | `ERR_MULTIPLE_ASIO_DRIVERS` / `ERR_ASIO_UNAVAILABLE` | `MockAudioBackend` ASIO fixture |
| Virtual Audio Cable Endpoints (VB-Cable / VAC / Voicemeeter) | Capture & Render via WASAPI | Paired WASAPI endpoints matched into `virtual_cable_group_key` (`CABLE`, `VB-Audio`, `Virtual Audio Cable`, `VoiceMeeter`) | 48 kHz `f32` PCM | Local User | Hardware/OS period (`4.0–10.0 ms`) | `ERR_SINGLE_CABLE_BIDIRECTIONAL` (`DR-001`) / `ERR_FEEDBACK_LOOP` (`DR-002`) | `MockAudioBackend` `CABLE-A` & `CABLE-B` fixtures |
| Local Windows Filesystem (`%APPDATA%` / `%LOCALAPPDATA%` / CLI `.wav`) | Local Read & Write | `std::fs` (`config.toml` ≤ `64 KB`), `tracing-appender` (`noisex.log` ≤ `15 MB`), `hound` (`.wav` ≤ `1 GB` streamed in `4096`-frame chunks) | UTF-8 TOML, UTF-8 logs, RIFF WAV | NTFS per-user ACL | `500 ms` config save debounce; `3 × 5 MB` rolling log cap | `ERR_CONFIG_CORRUPT` (`.bak` recovery) / `ERR_CLI_IO` / `ERR_INVALID_WAV` | `tempfile::TempDir` sandbox |

## Webhooks and events

None — `noiseX` is a 100% offline local desktop engine with zero webhooks or network callbacks.

---

## CLI contract (`noisex-cli`)

Traceable to `CAP-006` / `US-010`:

| Command | Arguments / flags | Output (`stdout` / `--json`) | Exit codes | Errors (`stderr`) |
|---|---|---|---|---|
| `noisex-cli devices` | `[--host wasapi\|asio\|all]` `[--json]` | Lists every `AudioEndpointInfo` with direction, host, sample rate, channels, and `(Virtual Cable)` marker (or JSON array of `AudioEndpointInfo`) | `0` ok · `2` invalid flag / host error | `ERR_ASIO_UNAVAILABLE` if `--host asio` requested when unavailable |
| `noisex-cli process` | `--input <PATH>` `--output <PATH>` `[--profile eco\|max]` `[--strength <0.0..1.0>]` `[--no-hpf]` `[--gate-dbfs <-70..-20>]` `[--rx-mode mono_centered\|dual_stereo]` `[--json]` | Streams input WAV through Adaptive Resampler + `DspChain`, writes clean WAV, prints `{ input_rms_dbfs, output_rms_dbfs, noise_floor_reduction_db, peak_dbfs, rtf, frames_processed }` | `0` ok · `2` I/O or invalid WAV/args | `ERR_CLI_IO` (missing file, `--input == --output`), `ERR_INVALID_WAV` |
| `noisex-cli bench` | `[--profile eco\|max\|both]` `[--channels <1..3>]` `[--duration-secs <1..60>]` `[--input <OPTIONAL_WAV>]` `[--assert-budgets]` `[--json]` | Benchmarks steady-state RTF and `CR-005` pipeline latency (`ms`), printing `{ profile, channels, rtf, target_rtf, estimated_latency_ms, target_latency_ms, zero_nans, passed }` | `0` passed · `1` budget assertion failed (`--assert-budgets`) · `2` invalid args | Prints violated `NFR-001` / `NFR-004` threshold on exit code `1` |

## Versioning and deprecation

- `noisex-core` Rust library follows Cargo SemVer (`0.1.x` pre-release → `1.0.0` at Gate G4).
- `config.toml` uses integer `schema_version = 1` with non-breaking additive defaults across `1.x` minor releases.
- `noisex-cli --json` output keys are additive-only within major version `1.x`.
