---
tier: 2
role: canonical-data-model
depends-on: architecture/system_design.md · domain/domain_rules.md · foundation/glossary.md
feeds-into: contracts/database_schema.md · contracts/api_contracts.md · contracts/ui_contracts.md
owner: AI-generated · human-approved
sync-rule: If this file changes, regenerate database_schema.md AND api_contracts.md AND ui_contracts.md
updated: 2026-12-18
---

# Data model

> AI instruction: This is the single source of truth for all persisted and runtime domain data structures. Do not define fields in `api_contracts.md`, `database_schema.md`, or `ui_contracts.md` that do not exist here. Every entity maps to a canonical entry in `foundation/glossary.md`.

---

## Entities

## AppConfig
**Description:** Root persisted user configuration stored atomically in `%APPDATA%\noiseX\config.toml`, governing active Pipeline Mode, endpoint bindings, DSP tuning, and UI preferences.
**Glossary ref:** `foundation/glossary.md` → `Pipeline Mode`, `Denoiser Profile`, `Suppression Strength`, `RX Channel Mode`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `schema_version` | `u32` | yes | no | `1` | Monotonic config schema version for forward migration |
| `pipeline_mode` | `enum(PipelineMode)` | yes | no | `OutboundOnly` | `OutboundOnly` · `InboundOnly` · `Bidirectional` |
| `auto_start_pipelines` | `bool` | yes | no | `false` | Start configured pipeline(s) automatically when `noiseX` opens |
| `start_minimized_to_tray` | `bool` | yes | no | `false` | Hide window to System Tray Controller on startup |
| `outbound_tx` | `PipelineEndpointConfig` | yes | no | default mic → first virtual cable | Embedded 1:1 TX endpoint config |
| `inbound_rx` | `PipelineEndpointConfig` | yes | no | second virtual cable → default headphones | Embedded 1:1 RX endpoint config |
| `rx_channel_mode` | `enum(RxChannelMode)` | yes | no | `MonoCentered` | `MonoCentered` · `DualStereo` |
| `mic_monitor_output` | `EndpointRef?` | no | no | default physical headphones | Target playback endpoint for `Mic Monitor` (`DR-002` validated) |
| `dsp` | `DspConfig` | yes | no | see `DspConfig` | Shared or pipeline-applied Hybrid DSP Chain parameters |
| `launch_at_login` | `bool` | yes | no | `false` | Opt-in Windows login auto-launch (`HKCU\...\Run`, `--minimized`) per `DR-011` |
| `hotkey_bypass` | `String` | yes | no | `"Ctrl+Alt+B"` | Rebindable global hotkey toggling Bypass Mode (`US-011`), sanitized on load |
| `hotkey_tx_mute` | `String` | yes | no | `"Ctrl+Alt+M"` | Rebindable global hotkey toggling TX Mute (`US-011`, `DR-010`), sanitized on load |
| `ui_advanced_open` | `bool` | yes | no | `false` | Remembers whether collapsible Advanced Drawer is expanded |

**Relationships:**
- embeds-one `PipelineEndpointConfig` as `outbound_tx`
- embeds-one `PipelineEndpointConfig` as `inbound_rx`
- embeds-optional `EndpointRef` as `mic_monitor_output`
- embeds-one `DspConfig` as `dsp`

---

## PipelineEndpointConfig
**Description:** Input capture and output render Audio Endpoint bindings plus target buffer sizing for a single `AudioPipeline` (`OutboundTx` or `InboundRx`).
**Glossary ref:** `foundation/glossary.md` → `Audio Pipeline`, `Audio Endpoint`, `Audio Host Backend`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `input_device` | `EndpointRef?` | no | no | `null` (auto-suggested on first run) | Capture Audio Endpoint |
| `output_device` | `EndpointRef?` | no | no | `null` (auto-suggested on first run) | Render Audio Endpoint |
| `preferred_buffer_frames` | `u32?` | no | no | `192` (`4.0 ms` @ 48 kHz) | Clamped to `[64, 2048]`; `null` lets host choose low-latency default |

**Relationships:**
- embeds-optional `EndpointRef` as `input_device`
- embeds-optional `EndpointRef` as `output_device`

---

## EndpointRef
**Description:** Persistent reference to a Windows Audio Endpoint combining host backend, stable driver ID, and human-readable display name fallback for USB hot-plug resilience (`US-007`).
**Glossary ref:** `foundation/glossary.md` → `Audio Endpoint`, `Audio Host Backend`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `host` | `enum(AudioHostKind)` | yes | no | `Wasapi` | `Wasapi` · `Asio` |
| `device_id` | `string(512)` | yes | no | — | Host-specific stable endpoint identifier |
| `display_name` | `string(256)` | yes | no | — | Fallback match key if Windows USB port re-assigns `device_id` |
| `asio_channel_index` | `u16?` | no | no | `null` | Optional 0-based channel offset on multi-channel ASIO interfaces |

---

## DspConfig
**Description:** User-tunable parameters controlling the 48 kHz `Hybrid DSP Chain` (`DR-007` clamped).
**Glossary ref:** `foundation/glossary.md` → `Hybrid DSP Chain`, `Denoiser Profile`, `Suppression Strength`, `Bypass Mode`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `profile` | `enum(DenoiserProfile)` | yes | no | `Eco` | `Eco` (`nnnoiseless`) · `Max` (`DeepFilterNet3`) |
| `suppression_strength` | `f32` | yes | no | `0.85` | Clamped to `[0.0, 1.0]` per `DR-007` (`0%`–`100%`) |
| `hpf_enabled` | `bool` | yes | no | `true` | Enables 2nd-order Butterworth High-Pass Filter |
| `hpf_cutoff_hz` | `f32` | yes | no | `80.0` | Clamped to `[60.0, 120.0] Hz` per `DR-007` |
| `vad_gate_enabled` | `bool` | yes | no | `true` | Enables post-neural VAD Noise Gate |
| `vad_gate_threshold_dbfs` | `f32` | yes | no | `-50.0` | Clamped to `[-70.0, -20.0] dBFS` per `DR-007` |
| `limiter_ceiling_dbfs` | `f32` | yes | no | `-0.5` | Clamped to `[-6.0, -0.1] dBFS` Soft Limiter ceiling |

---

## AudioEndpointInfo (Runtime Ephemeral)
**Description:** Live discovered metadata for an available Windows capture or render Audio Endpoint, enriched with Virtual Audio Cable heuristic badging (`US-005`).
**Glossary ref:** `foundation/glossary.md` → `Audio Endpoint`, `Virtual Audio Cable`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `device_id` | `string(512)` | yes | yes (per host+dir) | — | Primary runtime lookup key |
| `display_name` | `string(256)` | yes | no | — | OS friendly endpoint name |
| `host` | `enum(AudioHostKind)` | yes | no | `Wasapi` | `Wasapi` · `Asio` |
| `direction` | `enum(EndpointDirection)` | yes | no | — | `Input` (Capture) · `Output` (Render) |
| `default_sample_rate_hz` | `u32` | yes | no | `48000` | Native device sample rate (e.g. `44100`, `48000`) |
| `max_channels` | `u16` | yes | no | `2` | Supported hardware/virtual channel count |
| `is_default_os_device` | `bool` | yes | no | `false` | True if Windows default communication/multimedia endpoint |
| `is_virtual_cable` | `bool` | yes | no | `false` | True when name matches Virtual Audio Cable signatures (`CABLE`, `VB-Audio`, `Virtual Audio Cable`, `VoiceMeeter`) |
| `virtual_cable_group_key` | `string(128)?` | no | no | `null` | Normalized cable pair ID (e.g., `vb-cable-default`, `vb-cable-a`, `vb-cable-b`) used by `Feedback Loop Guard` (`DR-001`, `DR-002`) |

---

## EngineTelemetrySnapshot (Runtime Ephemeral)
**Description:** Wait-free atomic snapshot read at `10–60 Hz` by the `egui` UI to render status badges, dB meters, latency, RTF, and XRun counters (`US-008`).
**Glossary ref:** `foundation/glossary.md` → `Audio Pipeline`, `Mic Monitor`, `Clock Drift`, `XRun`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `outbound_tx` | `PipelineTelemetry` | yes | no | stopped defaults | Live TX pipeline state and meters |
| `inbound_rx` | `PipelineTelemetry` | yes | no | stopped defaults | Live RX pipeline state and meters |
| `mic_monitor_status` | `enum(MicMonitorStatus)` | yes | no | `off` | `off` · `active` |
| `mic_monitor_remaining_secs` | `f32` | yes | no | `0.0` | Countdown from `60.0` while `Mic Monitor` is `active` (`DR-004`) |
| `routing_validation` | `enum(RoutingValidation)` | yes | no | `valid` | `valid` · `invalid_missing_device` · `invalid_feedback_loop` · `invalid_single_cable_bidirectional` · `invalid_multiple_asio_drivers` |
| `active_warning_banner` | `string(256)?` | no | no | `null` | Non-fatal warning/error message mapped from `Error catalog` |

---

## PipelineTelemetry (Runtime Ephemeral)
**Description:** Per-pipeline atomic diagnostics and audio level metrics (`CR-002`, `CR-004`, `CR-005`).
**Glossary ref:** `foundation/glossary.md` → `Audio Pipeline`, `XRun`, `Clock Drift`

| Field | Type | Required | Unique | Default | Notes |
|-------|------|----------|--------|---------|-------|
| `pipeline_id` | `enum(PipelineId)` | yes | yes | — | `OutboundTx` · `InboundRx` |
| `status` | `enum(PipelineStatus)` | yes | no | `stopped` | `stopped` · `starting` · `running` · `bypassed` · `degraded_device_lost` · `error` |
| `input_rms_dbfs` | `f32` | yes | no | `-96.0` | Pre-DSP input level (`[-96.0, 0.0]`, `CR-002`) |
| `output_rms_dbfs` | `f32` | yes | no | `-96.0` | Post-DSP output level (`[-96.0, 0.0]`, `CR-002`) |
| `attenuation_db` | `f32` | yes | no | `0.0` | Instantaneous noise reduction (`>= 0.0 dB`, `CR-002`) |
| `vad_speech_prob` | `f32` | yes | no | `0.0` | Voice Activity probability `[0.0, 1.0]` |
| `estimated_latency_ms` | `f32` | yes | no | `0.0` | End-to-end latency (`CR-005`) |
| `dsp_rtf` | `f32` | yes | no | `0.0` | Moving-average DSP frame execution time / frame duration |
| `drift_ppm` | `f32` | yes | no | `0.0` | Adaptive Resampler PI ratio offset in parts-per-million (`CR-004`) |
| `sample_rate_in_hz` | `u32` | yes | no | `0` | Negotiated input stream sample rate |
| `sample_rate_out_hz` | `u32` | yes | no | `0` | Negotiated output stream sample rate |
| `xrun_count` | `u64` | yes | no | `0` | Cumulative ring buffer underruns + overruns since stream start |

---

## Entity relationship summary

```text
AppConfig 1 ── 2 PipelineEndpointConfig  (outbound_tx, inbound_rx)
PipelineEndpointConfig 1 ── 0..2 EndpointRef  (input_device, output_device)
AppConfig 1 ── 0..1 EndpointRef          (mic_monitor_output)
AppConfig 1 ── 1 DspConfig               (dsp)
EngineTelemetrySnapshot 1 ── 2 PipelineTelemetry (outbound_tx, inbound_rx)
EndpointRef >── 0..1 AudioEndpointInfo   (resolved dynamically at runtime by host + device_id / display_name)
```

---

## Soft delete strategy

**Approach:** Not applicable — `noiseX` stores a single flat TOML configuration document (`AppConfig`) with zero multi-row user records or relational tables. Resetting settings overwrites `config.toml` atomically with factory defaults.

---

## Field type reference

| Spec type | Rust (`serde`) | TOML (`config.toml`) | Notes |
|-----------|----------------|----------------------|-------|
| `u16` / `u32` / `u64` | `u16` / `u32` / `u64` | integer (`i64` subset) | Validated non-negative |
| `f32` | `f32` | float | Validated finite + clamped per `DR-007` |
| `bool` | `bool` | boolean | `true` / `false` |
| `string(n)` | `String` | string | Truncated/rejected if `len > n` |
| `enum(...)` | `#[derive(Serialize, Deserialize)]` Rust `enum` | lowercase/snake_case string | Exact literals from `foundation/glossary.md` |

---

## Lifecycle and classification

| Entity | Sensitivity | Retention | Deletion / anonymization | Audit required? |
|---|---|---|---|---|
| Live PCM Ring Buffers (`SpscAudioRing`) | **Restricted (Transient Voice)** | `< 150 ms` in volatile RAM only; never persisted (`DR-006`) | Overwritten continuously; zeroed/dropped on `StopPipeline` | No (must never be logged) |
| `AppConfig` (`config.toml`) | **Internal** (device names & numeric DSP knobs) | Until user uninstalls or deletes `%APPDATA%\noiseX` | Delete `%APPDATA%\noiseX\config.toml` | No |
| `EngineTelemetrySnapshot` | **Internal (Transient)** | In-memory atomics only | Dropped on process exit | No |
| Diagnostic Logs (`noisex.log`) | **Internal** | Rolling `3 × 5 MB` files in `%LOCALAPPDATA%\noiseX\logs\` | Auto-rotated; deleted on folder removal | No |

## Additional stores (if any)

- **Embedded Read-Only Neural Weights (`include_bytes!` in `.rodata`):** `nnnoiseless` built-in GRU tables (~180 KB) and `DeepFilterNet3` ONNX sub-models (~8.5 MB total) compiled immutable into the binary (`T-004`). Source of truth: verified upstream release artifacts checked by SHA-256 in `crates/noisex-dsp/build.rs`.

## Migration and seed data

- **Seed / First-Run Defaults:** Generated in-memory via `AppConfig::default()` combined with first-run device auto-suggestion (`WF-004`) when `config.toml` does not exist.
- **Schema Migration Rule:** `AppConfig::schema_version` starts at `1`. Future versions (`schema_version = 2+`) use `#[serde(default)]` additive fields plus pure migration functions `migrate_v1_to_v2(toml::Value) -> toml::Value` before typed deserialization; unparseable files back up to `config.toml.bak` (`NFR-009`).
