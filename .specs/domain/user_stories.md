---
tier: 1
role: user-requirements
depends-on: foundation/brief.md · foundation/glossary.md · domain/capabilities.md
feeds-into: domain/domain_rules.md · contracts/api_contracts.md · contracts/ui_contracts.md · execution/tasks.md · implementation/testing_strategy.md
owner: AI-generated · human-reviewed
updated: 2026-12-18
---

# User stories

> AI instruction: Every story must trace to a user role in `brief.md` **and** to a capability in `domain/capabilities.md` (`Capability:` field). Acceptance criteria are written as Given/When/Then and include at least one negative or edge case; they become the tests in `testing_strategy.md` and the E2E scenarios of the slice. Priority uses MoSCoW (Must/Should/Could/Won't). Add persona and journey notes below when the profile is Standard or Deep.

---

## Epic 1: Hybrid Voice DSP & Neural Profiles (`CAP-001`)

### US-001: Switch between Eco and Max Denoiser Profiles and tune Suppression Strength
As a **Voice Call User**,
I want to switch the active Denoiser Profile between `Eco` (`nnnoiseless`) and `Max` (`DeepFilterNet3`) and adjust Suppression Strength from `0%` to `100%`,
So that I can balance ultra-low CPU/latency against aggressive transient noise removal (such as mechanical keyboard typing) without making my voice sound unnatural.

**Capability:** `CAP-001`
**Acceptance criteria (Given/When/Then):**
- [ ] Given an active Audio Pipeline processing noisy 48 kHz speech, when the user selects `Eco` or `Max` at `100%` Suppression Strength, then background stationary/transient noise power is attenuated by at least `18 dB` on the reference WAV test fixture while speech remains intelligible and unclipped (`peak ≤ -0.1 dBFS`).
- [ ] Given an active Audio Pipeline, when the user moves the Suppression Strength slider continuously between `0%` and `100%`, then the DSP worker updates wet/dry attenuation atomically within `1` DSP frame (`≤ 20 ms`) with zero heap allocations and zero audible click/pop discontinuities.
- [ ] Given an active Audio Pipeline, when the user switches Denoiser Profile from `Eco` to `Max` (or vice versa), then the pipeline swaps to a pre-initialized denoiser state cleanly within `100 ms` without crashing or dropping the Windows audio endpoint handle.
- [ ] **Negative:** Given an out-of-range Suppression Strength value (`< 0.0` or `> 1.0`, or `NaN` in `config.toml`), when loaded or submitted to the engine controller, then the controller clamps/rejects the invalid value to `[0.0, 1.0]` (defaulting `NaN` to `0.85`) and logs a structured validation warning.
- [ ] **Edge:** Given `0%` Suppression Strength, when audio passes through the Hybrid DSP Chain, then the Neural Denoiser output is dry-blended (`0%` neural attenuation) while Soft Limiter anti-clipping protection still prevents output samples from exceeding `[-1.0, 1.0]`.

**Priority:** Must (P0)
**Depends on:** —

---

### US-002: Configure Pre/Post Classical Voice Chain and toggle click-free Bypass Mode
As a **Power Audio User**,
I want to toggle the `80 Hz` High-Pass Filter, adjust the VAD Noise Gate threshold, and toggle Bypass Mode on any active pipeline,
So that low-end desk rumble and silent-pause hiss are removed and I can instantly A/B compare raw vs. processed call audio.

**Capability:** `CAP-001`
**Acceptance criteria (Given/When/Then):**
- [ ] Given the `80 Hz` High-Pass Filter is enabled, when a `30 Hz` low-frequency rumble tone is fed into the Hybrid DSP Chain, then energy at `30 Hz` is attenuated by at least `15 dB` while `300 Hz–3400 Hz` speech frequencies remain within `±0.5 dB` passband ripple.
- [ ] Given the VAD Noise Gate threshold is configured within `[-70.0, -20.0] dBFS`, when input signal RMS drops below the configured threshold for longer than the `150 ms` hold window, then the gate applies `≥ 20 dB` floor attenuation over an `80 ms` smooth exponential release envelope (`attack ≤ 5 ms` when speech resumes).
- [ ] Given an active Audio Pipeline in `running` state, when the user toggles Bypass Mode on (via GUI or System Tray Controller), then the pipeline transitions to `bypassed` within `20 ms` using a `5 ms` linear crossfade so raw audio passes through with `< -60 dBFS` step-discontinuity transient.
- [ ] **Negative:** Given a VAD Noise Gate threshold outside `[-70.0, -20.0] dBFS` (or `NaN`) in `config.toml`, when validated, then the configuration loader clamps/rejects the out-of-bounds value and falls back to `-50.0 dBFS` (matching the UI slider range `[-70.0, -20.0] dBFS`).
- [ ] **Edge:** Given silence (`0.0` amplitude input frames) or denormal floating-point values (`< 1e-30`), when processed for `60` seconds, then biquad and neural stages flush denormals cleanly with zero CPU spike and zero `NaN`/`Inf` output samples.

**Priority:** Must (P0)
**Depends on:** US-001

---

## Epic 2: 3-Way Pipeline Routing & Real-Time Drift Engine (`CAP-002`)

### US-003: Select OutboundOnly, InboundOnly, or Bidirectional Pipeline Mode with drift-free streaming
As a **Voice Call User**,
I want to choose `OutboundOnly` (TX), `InboundOnly` (RX), or `Bidirectional` (TX + RX) Pipeline Mode from settings,
So that I can clean my own microphone going into a Virtual Audio Cable, clean noisy callers coming from a Virtual Audio Cable to my headphones, or run both at the same time during a long meeting.

**Capability:** `CAP-002`
**Acceptance criteria (Given/When/Then):**
- [ ] Given valid non-overlapping Audio Endpoints configured for TX (`Physical Mic` → `Virtual Cable A`) and RX (`Virtual Cable B` → `Headphones`), when the user selects `OutboundOnly`, `InboundOnly`, or `Bidirectional` and starts the engine, then only the selected pipeline(s) enter `running` state and deliver processed audio within the target latency budget (`≤ 25 ms` `Eco`, `≤ 35 ms` `Max`).
- [ ] Given input and output Audio Endpoints running at mismatched native sample rates (e.g., `44.1 kHz` input and `48 kHz` output) or independent hardware clocks (`±100 ppm` simulated drift), when streaming continuously for `60` minutes, then the Adaptive Resampler converts to/from the `48 kHz` DSP clock and holds ring-buffer fill level within `±2 ms` of target with `0` unrecovered XRuns.
- [ ] Given active DSP worker threads on Windows, when a pipeline starts, then each DSP worker registers with Windows MMCSS `"Pro Audio"` (`AvSetMmThreadCharacteristicsW`) and releases the handle cleanly on stop.
- [ ] **Negative:** Given `Bidirectional` mode is selected while RX Audio Endpoints are unset (empty), when the user clicks Start, then neither pipeline starts in an inconsistent partial state unless explicitly switched to `OutboundOnly`, and the UI highlights the missing RX endpoint (`invalid_missing_device`).
- [ ] **Edge:** Given the user switches directly from `Bidirectional` to `OutboundOnly` while in a live call, when applied, then Inbound Pipeline (RX) stops cleanly within `100 ms` while Outbound Pipeline (TX) continues streaming uninterrupted (`0` TX XRuns caused by stopping RX).

**Priority:** Must (P0)
**Depends on:** US-001

---

### US-004: Switch Inbound Pipeline (RX) between MonoCentered and DualStereo channel modes
As a **Power Audio User**,
I want to switch RX Channel Mode between `MonoCentered` and `DualStereo`,
So that I save CPU on standard mono Zoom/Teams calls (`MonoCentered`) while preserving left/right speaker panning on spatial Discord or gaming voice calls (`DualStereo`).

**Capability:** `CAP-002`
**Acceptance criteria (Given/When/Then):**
- [ ] Given Inbound Pipeline (RX) is set to `MonoCentered` with a 2-channel stereo input stream, when audio is captured, then L and R are linear-average downmixed (`0.5 * (L + R)`), processed through `1` mono Hybrid DSP Chain instance, and rendered identically to both Left and Right output channels.
- [ ] Given Inbound Pipeline (RX) is set to `DualStereo` with a 2-channel stereo input stream where speech is panned `100%` Left and noise is on Right, when processed, then `2` independent channel DSP states process L and R separately so speech remains panned Left (`> 30 dB` L/R separation preserved) and noise on Right is suppressed.
- [ ] **Negative:** Given an output Audio Endpoint that supports only `1` (mono) hardware channel while `DualStereo` is selected, when the stream initializes, then the output stage safely downmixes the processed stereo channels to mono rather than failing with a channel-count panic.
- [ ] **Edge:** Given the user switches RX Channel Mode from `MonoCentered` to `DualStereo` while RX is running, when applied, then the second channel DSP state is allocated off the real-time callback thread and swapped cleanly in `≤ 150 ms`.

**Priority:** Must (P0)
**Depends on:** US-003

---

## Epic 3: Device Discovery, Multi-Backend Support & Safety (`CAP-003`)

### US-005: Discover Audio Endpoints with Virtual Audio Cable badges and select WASAPI or ASIO backend
As a **Power Audio User**,
I want to enumerate available Windows input and output Audio Endpoints across `WASAPI` (default) and optional `ASIO` backends—with Virtual Audio Cables automatically badged,
So that I can easily wire up VB-Cable, USB headsets, or an ASIO XLR audio interface without guessing cryptic Windows device names.

**Capability:** `CAP-003`
**Acceptance criteria (Given/When/Then):**
- [ ] Given Windows audio devices including VB-Cable (`CABLE Input` / `CABLE Output`), VAC, or Voicemeeter endpoints, when device enumeration runs, then each endpoint exposes its ID, display name, host backend (`Wasapi` | `Asio`), direction, default sample rate, channel count, and `is_virtual_cable = true` badge for known virtual-cable descriptors.
- [ ] Given a build compiled with `--features asio` on a machine with an ASIO driver (e.g., ASIO4ALL or Focusrite USB ASIO), when the user switches an endpoint's Audio Host Backend to `Asio`, then available ASIO devices and channel selectors are listed and can feed into a `Wasapi` Virtual Audio Cable output.
- [ ] **Negative:** Given a build compiled *without* `--features asio` (or on a Windows system with zero ASIO drivers installed), when the user views Audio Host Backend settings, then `Asio` shows a clear disabled/unavailable message ("No ASIO drivers detected" or "Built without ASIO feature") instead of crashing COM initialization.
- [ ] **Edge:** Given the user installs VB-Cable or plugs in a new USB microphone while `noiseX` is already open, when they click "Refresh Devices" (or device notification triggers), then the endpoint dropdown updates within `500 ms` without interrupting active unrelated pipelines.

**Priority:** Must (P0)
**Depends on:** US-003

---

### US-006: Prevent acoustic and virtual-cable feedback loops via Feedback Loop Guard
As a **Voice Call User**,
I want `noiseX` to block self-looping device configurations before audio starts,
So that I never accidentally wire Outbound Pipeline (TX) and Inbound Pipeline (RX) into the same single Virtual Audio Cable and trigger a deafening feedback loop.

**Capability:** `CAP-003`
**Acceptance criteria (Given/When/Then):**
- [ ] **Negative (Core Guard):** Given `Bidirectional` mode is selected, when Outbound Pipeline (TX) output and Inbound Pipeline (RX) input belong to the **same** Virtual Audio Cable pair (e.g., `CABLE Input (VB-Audio Virtual Cable)` and `CABLE Output (VB-Audio Virtual Cable)`), then Feedback Loop Guard returns `invalid_single_cable_bidirectional`, blocks pipeline activation, and displays actionable guidance ("Bidirectional mode requires two separate virtual cables, e.g., VB-Cable A and VB-Cable B").
- [ ] **Negative:** Given any single pipeline (`TX` or `RX`), when its input endpoint and output endpoint resolve to the same physical/virtual loopback pair, then Feedback Loop Guard returns `invalid_feedback_loop` and refuses to start the stream.
- [ ] **Negative (Multi-ASIO Driver Guard):** Given two or more active endpoints are assigned to `Asio` Audio Host Backend using **different** ASIO driver names simultaneously in the same process, when validated, then Feedback Loop Guard returns `invalid_multiple_asio_drivers` and instructs the user to use the same multi-channel ASIO interface or pair ASIO input with WASAPI Virtual Audio Cable output.
- [ ] Given two distinct Virtual Audio Cables (`CABLE-A` for TX output and `CABLE-B` for RX input) plus physical Mic and Headphones, when `Bidirectional` mode is validated, then Feedback Loop Guard returns `valid` and allows activation.
- [ ] **Edge:** Given `OutboundOnly` is active on `CABLE Input` and the user attempts to hot-switch to `Bidirectional` with RX also pointing at `CABLE Output`, when validated, then the mode switch is rejected while keeping `OutboundOnly` safely running.

**Priority:** Must (P0)
**Depends on:** US-005

---

### US-007: Gracefully recover from mid-call Audio Endpoint disconnect / hot-plug
As a **Voice Call User**,
I want `noiseX` to pause a pipeline cleanly if my USB mic or headset disconnects mid-call and automatically resume when I plug it back in,
So that a loose cable or Bluetooth reconnect does not crash the app or force me to reconfigure everything during a meeting.

**Capability:** `CAP-003`
**Acceptance criteria (Given/When/Then):**
- [ ] Given an active Audio Pipeline in `running` state, when Windows reports `AUDCLNT_E_DEVICE_INVALIDATED` / stream error on unplug, then within `250 ms` the affected pipeline transitions to `degraded_device_lost`, tears down the dead stream without panicking, and updates the GUI banner and System Tray Controller tooltip.
- [ ] Given a pipeline in `degraded_device_lost` state, when the matching Audio Endpoint ID (or fallback display name) reappears within `5` minutes, then the device watcher automatically reopens the stream and restores `running` state within `3` seconds.
- [ ] **Negative:** Given only the RX headphones unplug during a `Bidirectional` call while the TX USB microphone remains connected, when RX enters `degraded_device_lost`, then Outbound Pipeline (TX) continues transmitting clean mic audio uninterrupted.
- [ ] **Edge:** Given the user manually clicks `Stop` while a pipeline is polling in `degraded_device_lost` state, when stopped, then auto-reconnect polling cancels immediately and status becomes `stopped`.

**Priority:** Must (P0)
**Depends on:** US-005

---

## Epic 4: Self-Test Onboarding, Tray GUI & CLI Verification (`CAP-004`, `CAP-005`, `CAP-006`)

### US-008: Audition voice with Mic Monitor ("Hear Myself") and inspect Live Diagnostics
As a **Voice Call User**,
I want to click `"Test Mic"` (Mic Monitor) to temporarily hear my denoised voice in my headphones and view live dB meters, noise-reduction activity, latency (`ms`), RTF, and XRuns,
So that I can verify my microphone and noise suppression sound right before joining a call without leaving echo enabled during the call.

**Capability:** `CAP-004`
**Acceptance criteria (Given/When/Then):**
- [ ] Given the compact main GUI view is open with a valid TX microphone and a valid physical playback endpoint, when the user clicks the top-level `"Test Mic"` button (`≤ 2` clicks from app open, `OBJ-005`), then `Mic Monitor` transitions to `active`, processed TX audio is teed to the physical playback endpoint with a visible active warning badge, and `60` FPS input/output/attenuation dB meters animate smoothly.
- [ ] Given `Mic Monitor` is `active`, when the user closes/hides the GUI window to the system tray **or** `60` seconds elapse continuously, then `Mic Monitor` automatically turns `off` so the user never enters a live call hearing delayed self-echo.
- [ ] Given any running Audio Pipeline, when viewing the Diagnostics bar, then estimated end-to-end pipeline latency (`ms`), DSP Real-Time Factor (`RTF %`), sample rate, and cumulative `XRun` count update at `10 Hz` via lock-free atomic reads.
- [ ] **Negative:** Given the user selects a `Mic Monitor` playback endpoint that matches an active capture `Virtual Audio Cable` pair (feedback risk `R-002`) or fails to open (e.g., locked in exclusive mode), when `"Test Mic"` is clicked, then Feedback Loop Guard / controller keeps `Mic Monitor` `off` and displays a non-fatal error without disrupting the TX Virtual Audio Cable output.
- [ ] **Edge:** Given the user toggles Bypass Mode while `Mic Monitor` is `active`, when toggled, then the user immediately hears raw vs. denoised voice in their headphones for instant A/B comparison.

**Priority:** Must (P0)
**Depends on:** US-002, US-006

---

### US-009: Control noiseX via compact Pure-Rust GUI, System Tray Controller, and persisted TOML config
As a **Voice Call User**,
I want `noiseX` to save my pipeline settings across restarts and keep running silently from the Windows system tray when I close the compact window,
So that I set up my virtual cables once and use near-zero desktop resources during daily work.

**Capability:** `CAP-005`
**Acceptance criteria (Given/When/Then):**
- [ ] Given the user configures Pipeline Mode, Audio Endpoints, Denoiser Profile, Suppression Strength, and Advanced DSP settings, when settings change, then `noiseX` persists them atomically (write-temp + rename) to `%APPDATA%\noiseX\config.toml` (debounced `500 ms`) and restores them on next launch.
- [ ] Given `noiseX` is running an active `Bidirectional` Audio Pipeline (even with `Max` profile and `DualStereo` RX), when the user clicks the window Close (`X`) button, then the `eframe` window hides to the Windows system tray with `0%` UI repaint/GPU usage and steady-state process working-set memory remains `< 80 MB RAM` (`OBJ-004`), while tray right-click menu provides `Open noiseX`, `Bypass Noise Cancellation`, `Start / Stop Engine`, and `Quit noiseX`.
- [ ] Given the user clicks `Quit noiseX` from the System Tray Controller menu, when triggered, then all active audio streams stop cleanly, MMCSS handles release, final config flushes, and the process exits with code `0` within `1` second.
- [ ] **Negative:** Given `%APPDATA%\noiseX\config.toml` is corrupted (invalid TOML syntax), when `noiseX` launches, then it backs up the corrupt file to `config.toml.bak`, boots safely with default settings (`OutboundOnly`, `Eco`, `85%` strength, `stopped`), and notifies the user in the status banner.
- [ ] **Edge:** Given the user attempts to launch a second instance of `noiseX.exe`, when detected (named Windows mutex), then the second process signals/focuses the existing instance and exits cleanly rather than fighting over the same audio devices.

**Priority:** Must (P0)
**Depends on:** US-003, US-008

---

### US-010: Enumerate endpoints, process offline WAV fixtures, and benchmark RTF/latency via `noisex-cli`
As a **Power Audio User**,
I want a command-line harness (`noisex-cli`) that enumerates Audio Endpoints (`devices`), processes noisy `.wav` files through the exact Hybrid DSP Chain + Adaptive Resampler (`process`), and benchmarks RTF and pipeline latency (`bench`),
So that DSP audio quality, CPU performance, device discovery, and regression tests run deterministically without requiring live voice calls on every code change.

**Capability:** `CAP-006`
**Acceptance criteria (Given/When/Then):**
- [ ] Given Windows audio devices are present, when running `noisex-cli devices`, then all capture and render Audio Endpoints across `Wasapi` (and `Asio` when compiled with `--features asio`) are printed with ID, name, sample rate, channels, and `(Virtual Cable)` badge, exiting `0`.
- [ ] Given a mono or stereo `.wav` fixture (`16 kHz`, `44.1 kHz`, or `48 kHz`) containing reference noisy speech, when running `noisex-cli process --input noisy.wav --output clean.wav --profile eco|max --strength 1.0`, then `clean.wav` is written with `≥ 18 dB` background noise floor reduction (`OBJ-003`), `0` NaNs, `0` clipped frames, and printed summary metrics (input RMS, output RMS, noise attenuation dB, processing RTF).
- [ ] Given a `10`-second `48 kHz` noisy speech WAV fixture, when running `noisex-cli bench --profile eco` and `noisex-cli bench --profile max` in `--release` mode, then measured RTF meets `OBJ-004` (`≤ 0.05` for `Eco`, `≤ 0.20` for `Max`), algorithmic + buffer pipeline latency estimate meets `OBJ-001` (`≤ 25 ms` for `Eco`, `≤ 35 ms` for `Max`), and the command exits `0`.
- [ ] **Negative:** Given a non-existent input path or unsupported corrupt file passed to `noisex-cli process`, when executed, then `noisex-cli` prints a clear human-readable error to `stderr` and exits with non-zero exit code (`2`) without panicking.
- [ ] **Edge:** Given a zero-length (`0` audio frames) WAV file, when passed to `noisex-cli process`, then it produces a valid zero-frame output WAV (or clear empty-input message) with `0` division-by-zero panics in RMS/RTF calculations.

**Priority:** Must (P0)
**Depends on:** US-001, US-002

---

### US-011: Toggle Bypass Mode and TX Mute from anywhere via rebindable global hotkeys
As a **Voice Call User**,
I want rebindable system-wide keyboard shortcuts (defaults `Ctrl+Alt+B` for Bypass and `Ctrl+Alt+M` for TX Mute),
so that I can mute myself or A/B the denoiser mid-call without switching away from Zoom/Teams/Discord or colliding with the apps' own `Ctrl+Shift+M` mute shortcut.

**Capability:** `CAP-007`
**Acceptance criteria (Given/When/Then):**
- [ ] Given the engine is running, when the Bypass hotkey fires, then Bypass Mode toggles exactly as the GUI/tray switch does (`5 ms` crossfade, `DR-005` zero-alloc on the audio path).
- [ ] Given TX is running, when the TX Mute hotkey fires, then TX output renders silence to the virtual cable while the pipeline stays `running` and RX is unaffected (`DR-010`); firing again unmutes.
- [ ] Given the Advanced Drawer, when the user rebinds either hotkey (including clearing it to unbound), then the new binding persists in `config.toml` (`hotkey_bypass`/`hotkey_tx_mute`), takes effect without restart, and is sanitized on load (unparseable → default; duplicate chord → TX Mute unbound).
- [ ] **Negative:** Given a hotkey is already registered by another application (registration failure at startup or rebind), then noiseX shows a non-blocking `StatusBanner` naming the conflict, keeps the previous binding, and never crashes or blocks the audio engine.
- [ ] **Edge:** Given TX Mute is active and the user toggles Bypass, then TX output stays silent (`DR-010` mute overrides bypassed dry audio) until unmuted.

**Priority:** Should (R2)
**Depends on:** US-002, US-009

---

### US-012: Optionally launch noiseX automatically at Windows login, minimized to tray
As a **Voice Call User**,
I want an opt-in "Start with Windows" setting,
so that after reboot/logon noiseX is already running hidden in the system tray with my last pipeline mode restored, without a window popping up over my first call.

**Capability:** `CAP-008`
**Acceptance criteria (Given/When/Then):**
- [ ] Given the user enables **Start with Windows** in settings, then `noiseX` is registered under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` as `"<exe path>" --minimized` (current-user hive only, never `HKLM`/`SYSTEM`, `DR-011`); disabling the setting removes the value.
- [ ] Given `--minimized` at launch, when the app starts, then the window stays hidden in the system tray (`0` repaints while hidden, `NFR-005`), and if `auto_start_pipelines = true` the configured `pipeline_mode` pipelines start automatically; otherwise the engine stays `stopped` until Start (tray or window).
- [ ] Given `launch_at_login = true` persisted in `config.toml` but the Run value missing/stale (e.g. exe moved), then startup self-heals the Run value when the app next runs visibly and logs a `WARN`.
- [ ] **Negative:** Given registry access is denied, when toggling the setting, then noiseX shows the mapped `EngineErrorCode` guidance, leaves `launch_at_login = false`, and continues running normally.
- [ ] **Edge:** Given a second launch (`DR-008`) with `--minimized`, then the running instance is signalled as usual and the second process exits `0` without unhiding the window.

**Priority:** Could (R2)
**Depends on:** US-009

---

## Story index

| ID | Title | Role | Capability | Priority | Status |
|----|-------|------|------------|----------|--------|
| US-001 | Switch between Eco and Max Denoiser Profiles and tune Suppression Strength | Voice Call User | CAP-001 | Must (P0) | todo |
| US-002 | Configure Pre/Post Classical Voice Chain and toggle click-free Bypass Mode | Power Audio User | CAP-001 | Must (P0) | todo |
| US-003 | Select OutboundOnly, InboundOnly, or Bidirectional Pipeline Mode with drift-free streaming | Voice Call User | CAP-002 | Must (P0) | todo |
| US-004 | Switch Inbound Pipeline (RX) between MonoCentered and DualStereo channel modes | Power Audio User | CAP-002 | Must (P0) | todo |
| US-005 | Discover Audio Endpoints with Virtual Audio Cable badges and select WASAPI or ASIO backend | Power Audio User | CAP-003 | Must (P0) | todo |
| US-006 | Prevent acoustic and virtual-cable feedback loops via Feedback Loop Guard | Voice Call User | CAP-003 | Must (P0) | todo |
| US-007 | Gracefully recover from mid-call Audio Endpoint disconnect / hot-plug | Voice Call User | CAP-003 | Must (P0) | todo |
| US-008 | Audition voice with Mic Monitor ("Hear Myself") and inspect Live Diagnostics | Voice Call User | CAP-004 | Must (P0) | todo |
| US-009 | Control noiseX via compact Pure-Rust GUI, System Tray Controller, and persisted TOML config | Voice Call User | CAP-005 | Must (P0) | todo |
| US-010 | Enumerate endpoints, process offline WAV fixtures, and benchmark RTF/latency via `noisex-cli` | Power Audio User | CAP-006 | Must (P0) | todo |
| US-011 | Toggle Bypass Mode and TX Mute from anywhere via rebindable global hotkeys | Voice Call User | CAP-007 | Should (R2) | todo |
| US-012 | Optionally launch noiseX automatically at Windows login, minimized to tray | Voice Call User | CAP-008 | Could (R2) | todo |

---

## Personas and journeys (Standard)

| Persona | Goals | Pain points | Key journey (see `contracts/user_flows.md`) |
|---|---|---|---|
| **Remote Call Professional ("Maya")** | Clean both her own typing/fan noise and noisy callers on Teams/Zoom with zero hassle | Single VB-Cable confusion; forgets self-monitor on; hates heavy Electron apps eating battery | **FLOW-001 & FLOW-002:** Launch `noiseX` → pick Mic & `CABLE Input` in `OutboundOnly` → click `"Test Mic"` & slide Suppression Strength → close window to tray → select `CABLE Output` as Mic in Teams/Zoom |
| **Pro-Audio / Spatial Voice Caller ("Alex")** | Use ASIO XLR mic + preserve stereo panning on incoming Discord voice chat with ultra-low latency | ASIO4ALL/interface doesn't talk to Discord directly; mono denoisers collapse Discord left/right spatial audio | **FLOW-003:** Open Advanced Drawer → set TX Input = ASIO XLR Mic, TX Output = `CABLE-A Input` (WASAPI), RX Input = `CABLE-B Output`, RX Output = Headphones, RX Mode = `DualStereo`, Profile = `Max` → verify Loop Guard `valid` & `< 35 ms` latency |

**Journey notes:**
- **First-time path:** Starts in `stopped` state with auto-suggested default physical mic and first detected Virtual Audio Cable (if installed). If no Virtual Audio Cable is detected on the system, a helpful banner guides the user to install VB-Cable while still allowing `"Test Mic"` local audition!
- **Error path:** Selecting `Bidirectional` with only 1 Virtual Audio Cable immediately triggers `Feedback Loop Guard` inline explanation before opening audio handles; unplugging a USB headset mid-call enters `degraded_device_lost` and auto-recovers on replug.

## Won't-do (this release)

- **Global Keyboard Hotkeys (`CAP-007`) & Windows Registry Auto-Start (`CAP-008`):** Promoted to Milestone M2 / R2 (v1.1) by `CR-004` (stories `US-011`, `US-012`); signed MSI/Winget installer deferred until a code-signing certificate is available (portable ZIP remains the distribution).
- **Custom Windows Kernel Virtual Audio Driver (`.sys`):** Out of scope; `noiseX` pairs with user-installed VB-Cable / VAC.
- **Acoustic Echo Cancellation (AEC), Cloud Sync, macOS/Linux:** Out of scope per `foundation/brief.md`.
