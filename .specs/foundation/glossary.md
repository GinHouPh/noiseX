---
tier: 0
role: canonical-vocabulary
owner: human + AI (append-only)
scope: all files must use these exact terms — no synonyms
updated: 2026-12-18
---

# Glossary

> AI instruction: Read this before writing any spec or code. Every term used across all
> files must match the definitions here exactly. If a new domain term appears during
> generation, add it here before continuing. Never use synonyms for defined terms.

---

## How to add a term

1. Place it alphabetically
2. Write a single precise definition (one sentence)
3. Note if it maps to a specific data entity, API resource, or UI concept
4. Add the date it was introduced

---

## Terms

### Adaptive Resampler
**Definition:** A real-time sample-rate converter (`rubato`) that converts arbitrary endpoint sample rates to/from the 48 kHz internal DSP clock while dynamically adjusting its resampling ratio to keep ring-buffer fill level stable against Clock Drift.
**Maps to:** `noisex_audio::resampler::AdaptiveResampler`
**Added:** 2026-12-18

---

### Audio Endpoint
**Definition:** A single Windows capture (input) or render (output) sound device exposed by an Audio Host Backend, identified by stable host ID and human-readable display name.
**Maps to:** `AudioEndpointInfo` struct / UI Device Selector dropdown
**Added:** 2026-12-18

---

### Audio Host Backend
**Definition:** The Windows driver interface used to enumerate Audio Endpoints and open real-time PCM streams—either `Wasapi` (default Shared Low-Latency) or `Asio` (optional Cargo feature).
**Maps to:** `AudioHostKind` enum (`Wasapi` | `Asio`)
**Added:** 2026-12-18

---

### Audio Pipeline
**Definition:** A single unidirectional real-time processing graph consisting of an input Audio Endpoint stream, input SPSC ring buffer, dedicated MMCSS DSP worker thread (resampler + Hybrid DSP Chain), output SPSC ring buffer, and output Audio Endpoint stream.
**Maps to:** `AudioPipeline` (`noisex-core`)
**Added:** 2026-12-18

---

### Bypass Mode
**Definition:** A runtime toggle on an active Audio Pipeline that skips the Hybrid DSP Chain while keeping audio routing and resampling live with zero click/pop discontinuity, allowing instant A/B comparison.
**Maps to:** `PipelineParams::bypass` atomic flag / Tray & GUI Bypass toggle
**Added:** 2026-12-18

---

### Global Hotkey
**Definition:** A user-rebindable system-wide keyboard shortcut (e.g. `Ctrl+Alt+B`) registered with the OS shell so it fires while any call application has focus (`US-011`).
**Maps to:** `AppConfig::hotkey_bypass` / `hotkey_tx_mute`, `noisex-app` hotkey registration
**Added:** 2026-12-22

---

### TX Mute
**Definition:** A runtime toggle that renders digital silence on the OutboundTx output while the pipeline keeps running — the caller hears nothing, RX audio is unaffected, and Bypass state is preserved underneath (`DR-010`).
**Maps to:** `EngineHandle::set_tx_mute` / DSP `tx_mute` atomic
**Added:** 2026-12-22

---

### Login Auto-Launch
**Definition:** Opt-in Windows sign-in startup via the per-user `HKCU\...\Run` registry value invoking `noiseX --minimized`, restoring the persisted pipeline mode hidden in the system tray (`DR-011`).
**Maps to:** `AppConfig::launch_at_login`, `noisex-app::startup`
**Added:** 2026-12-22

---

### Clock Drift
**Definition:** The slight frequency discrepancy between two independent audio hardware or virtual-cable sample clocks that causes ring buffers to slowly empty (underrun) or fill (overrun) unless corrected by an Adaptive Resampler.
**Maps to:** `DriftController` telemetry metric (`drift_ppm`)
**Added:** 2026-12-18

---

### Denoiser Profile
**Definition:** The user-selected neural voice-isolation engine inside the Hybrid DSP Chain: `Eco` (`nnnoiseless` / RNNoise, 10 ms frame, ultra-low CPU) or `Max` (`DeepFilterNet3`, 20 ms frame, maximum transient and stationary noise isolation).
**Maps to:** `DenoiserProfile` enum (`Eco` | `Max`)
**Added:** 2026-12-18

---

### Feedback Loop Guard
**Definition:** A pre-flight and hot-config validation rule that blocks starting or reconfiguring pipelines when Audio Endpoint assignments would create an acoustic or virtual-cable loopback (such as Outbound Pipeline output matching Inbound Pipeline input on the same Virtual Audio Cable).
**Maps to:** `RoutingValidator` (`noisex-core`) / Domain Rule `DR-001`
**Added:** 2026-12-18

---

### Hybrid DSP Chain
**Definition:** The ordered 48 kHz real-time voice signal-processing stages executed per channel: 80 Hz High-Pass Filter → Neural Denoiser (`Eco` or `Max`) blended by Suppression Strength → VAD Noise Gate → Soft Limiter.
**Maps to:** `DspChain` (`noisex-dsp`)
**Added:** 2026-12-18

---

### Inbound Pipeline (RX)
**Definition:** The Audio Pipeline that captures incoming voice-call audio from a Virtual Audio Cable capture endpoint, removes caller background noise, and renders clean audio to the user's physical headphones or speakers.
**Maps to:** `PipelineId::InboundRx`
**Added:** 2026-12-18

---

### Mic Monitor
**Definition:** A temporary self-test routing mode (`"Hear Myself"`) that tees the processed Outbound Pipeline (TX) output directly to the user's physical playback Audio Endpoint so they can audition their denoised voice before a call, auto-disabling when the GUI closes or times out.
**Maps to:** `MicMonitorController` / UI `"Test Mic"` toggle
**Added:** 2026-12-18

---

### Outbound Pipeline (TX)
**Definition:** The Audio Pipeline that captures raw speech from the user's physical microphone, removes local background noise, and renders clean voice audio into a Virtual Audio Cable render endpoint for consumption by voice-call applications.
**Maps to:** `PipelineId::OutboundTx`
**Added:** 2026-12-18

---

### Pipeline Mode
**Definition:** The top-level routing topology chosen by the user in settings: `OutboundOnly` (TX active), `InboundOnly` (RX active), or `Bidirectional` (both TX and RX active concurrently on distinct Virtual Audio Cables).
**Maps to:** `PipelineMode` enum (`OutboundOnly` | `InboundOnly` | `Bidirectional`)
**Added:** 2026-12-18

---

### RX Channel Mode
**Definition:** The channel-processing topology for the Inbound Pipeline (RX): `MonoCentered` (downmixes stereo input to mono, processes 1 DSP channel, and duplicates to L/R output) or `DualStereo` (processes Left and Right channels through two independent DSP instances to preserve spatial voice panning).
**Maps to:** `RxChannelMode` enum (`MonoCentered` | `DualStereo`)
**Added:** 2026-12-18

---

### Suppression Strength
**Definition:** A continuous user parameter (`0.0` to `1.0`, displayed as `0%`–`100%`) controlling the wet/dry blend or maximum attenuation ceiling applied by the Neural Denoiser so users can balance dead-silent isolation against natural room ambience.
**Maps to:** `DspParams::strength` (`AtomicU32` float bits) / UI Strength slider
**Added:** 2026-12-18

---

### System Tray Controller
**Definition:** The persistent Windows notification-area icon and context menu that keeps `noiseX` running with 0% GPU usage when the compact GUI window is closed, providing one-click Bypass, Pipeline Mode status, and window restore/quit actions.
**Maps to:** `TrayController` (`noisex-app`)
**Added:** 2026-12-18

---

### Virtual Audio Cable
**Definition:** A third-party Windows WDM/WASAPI loopback audio driver (such as VB-Cable, VB-Cable A/B, Virtual Audio Cable, or Voicemeeter VAIO) presenting paired render (`Input`) and capture (`Output`) Audio Endpoints used to bridge `noiseX` with desktop voice-call applications.
**Maps to:** `AudioEndpointInfo::is_virtual_cable` heuristic badge
**Added:** 2026-12-18

---

### XRun
**Definition:** An audio buffer underrun (output callback starved of samples) or overrun (input callback ring buffer full) event counted atomically as a primary real-time health diagnostic.
**Maps to:** `PipelineTelemetry::xrun_count` (`AtomicU64`)
**Added:** 2026-12-18

---

## Forbidden synonyms

> These pairs are common sources of drift. Use only the left-hand term everywhere.

| Use this | Never use this |
|----------|---------------|
| Outbound Pipeline (TX) | Mic stream, Upload pipeline, Sender pipe |
| Inbound Pipeline (RX) | Speaker stream, Download pipeline, Receiver pipe |
| Denoiser Profile | AI preset, Model tier, Quality mode |
| Audio Endpoint | Sound card, Jack, Port |
| Audio Host Backend | Sound API, Driver type |
| Suppression Strength | Wetness, Intensity, Noise level |
| Mic Monitor | Loopback test, Sidetone mode, Self-listen |
| XRun | Drop, Glitch count, Buffer miss |

---

## Status values

> Standardized status strings used across entities and APIs.

| Entity | Allowed statuses |
|--------|-----------------|
| `AudioPipeline` | `stopped` · `starting` · `running` · `bypassed` · `degraded_device_lost` · `error` |
| `MicMonitor` | `off` · `active` |
| `RoutingValidation` | `valid` · `invalid_missing_device` · `invalid_feedback_loop` · `invalid_single_cable_bidirectional` · `invalid_multiple_asio_drivers` |

---

## Spec-system terms

| Term | Meaning |
|---|---|
| Tier | A layer of spec documents (0–5) |
| Profile | Project size: Light / Standard / Deep |
| Mode | Plan / Build / Release |
| Gate | A human decision point (G1–G4) |
| Slice | A user-visible capability cut through all layers |
| Baseline | An approved, tagged plan (`baseline/vN`) |
| Claim | The branch `claim/TASK-NNN`; its existence means the task is taken |
| Evidence file | `state/completed/TASK-NNN.md`; its presence on `main` means the task is done |
| Lane | A group of tasks owned by one module, parallel to other lanes |
| Spike | A time-boxed experiment answering one uncertainty |
