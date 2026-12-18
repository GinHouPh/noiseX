---
tier: 1
role: product-definition-and-scope
depends-on: foundation/brief.md · foundation/research.md · foundation/assumptions.md
feeds-into: domain/user_stories.md · execution/milestones.md · state/traceability.md
owner: AI-generated in P2 · human-approved at Gate G1
sync-rule: If scope changes, regenerate domain/user_stories.md (affected stories) and execution/milestones.md.
updated: 2026-12-18
---

# Capabilities & Scope

> AI instruction: This file defines what the product is and where it stops. Every capability must trace to an objective; cut or justify any that do not. Write non-goals explicitly — they prevent more scope creep than any other line in the specs. Scope changes after Gate G1 go through `state/change_requests.md`.

---

## Vision

For Windows desktop users on daily voice calls, **noiseX** delivers instant, 100% offline, ultra-low-latency voice noise cancellation across both outbound microphones and inbound call audio using Pure Rust and virtual audio cables—without cloud accounts, GPU vendor lock-in, or background bloat.

## Objectives

| ID | Objective | Metric | Target | How measured |
|---|---|---|---|---|
| OBJ-001 | Imperceptible voice-call latency | End-to-end pipeline latency (input capture → DSP → drift buffer → output render) | ≤ 25 ms (`Eco`) and ≤ 35 ms (`Max`) at 48 kHz WASAPI low-latency | Loopback / CLI latency benchmark & live telemetry readout |
| OBJ-002 | Glitch-free continuous call stability | XRuns and ring-buffer drift across independent clock domains | 0 unrecovered XRuns and drift bounded within ±2 ms over 60-minute continuous dual-stream soak test | Continuous soak test & live atomic `xrun_count` |
| OBJ-003 | Effective stationary & transient voice noise suppression | Background noise attenuation (SNR improvement) with intact speech | ≥ 18 dB noise floor reduction on noisy voice WAV fixtures (`Eco` & `Max`), 0 NaN/clipped samples | Offline `noisex-cli process` automated WAV test suite |
| OBJ-004 | Lightweight CPU & memory footprint | Steady-state CPU real-time factor (RTF), RAM, and minimized GPU load | RTF ≤ 0.05 (`Eco`) and ≤ 0.20 (`Max`) per mono 48 kHz channel; < 80 MB RAM; ~0% GPU when hidden to tray | `noisex-cli bench` + Windows process resource monitor |
| OBJ-005 | Safe, foolproof virtual-cable routing | Loop prevention & self-test onboarding | 100% of feedback-loop endpoint pairs blocked pre-start; Mic Monitor self-test operable in ≤ 2 clicks | Routing validator unit tests + UAT |

## Capability map

Capabilities are product areas that users can do something with. Each is delivered by one or more slices.

| ID | Capability | Objective | Priority (MoSCoW) | Release | Stories |
|---|---|---|---|---|---|
| CAP-001 | **Hybrid Voice DSP Chain (`Eco` & `Max`)** — 48 kHz High-Pass Filter, switchable `Eco` (`nnnoiseless`) and `Max` (`DeepFilterNet3`) neural denoisers, `0%–100%` Suppression Strength, VAD Noise Gate, Soft Limiter, and click-free Bypass Mode | OBJ-003, OBJ-004 | Must | MVP | US-001, US-002 |
| CAP-002 | **Selectable 3-Way Pipeline Routing & Adaptive Clock-Drift Engine** — `OutboundOnly` (TX), `InboundOnly` (RX), and `Bidirectional` (TX + RX) real-time pipelines with 48 kHz Adaptive Resampler, MMCSS `"Pro Audio"` scheduling, and switchable `MonoCentered` / `DualStereo` RX Channel Mode | OBJ-001, OBJ-002, OBJ-004 | Must | MVP | US-003, US-004 |
| CAP-003 | **Multi-Backend Device Discovery, Loop Guard & Resilience** — Per-endpoint WASAPI Shared Low-Latency (default) and optional ASIO backend selection, Virtual Audio Cable badge detection, Feedback Loop Guard, and hot-unplug auto-recovery | OBJ-002, OBJ-005 | Must | MVP | US-005, US-006, US-007 |
| CAP-004 | **Mic Monitor (`"Hear Myself"`) & Live Diagnostics** — One-click temporary TX self-audition to physical headphones with auto-shutoff, plus live 60 FPS input/output/reduction dB meters, latency (`ms`), RTF/CPU, and XRun counters | OBJ-001, OBJ-005 | Must | MVP | US-008 |
| CAP-005 | **Compact Pure-Rust GUI, System Tray Controller & Config Persistence** — `eframe`/`egui` main + advanced drawer window, `tray-icon` background operation (0% GPU when closed to tray), and TOML settings persistence in `%APPDATA%\noiseX\config.toml` | OBJ-004, OBJ-005 | Must | MVP | US-009 |
| CAP-006 | **Offline CLI Verification & Benchmark Harness (`noisex-cli`)** — Deterministic WAV denoising (`process`), real-time factor & latency benchmark (`bench`), and audio endpoint enumeration (`devices`) | OBJ-001, OBJ-003, OBJ-004 | Must | MVP | US-010 |
| CAP-007 | **Global Keyboard Hotkeys** — User-rebindable system-wide shortcuts to toggle Bypass Mode or mute TX mid-call without hotkey collisions against Discord/Teams | OBJ-005 | Should | R2 | — (R2) |
| CAP-008 | **Windows Startup Auto-Launch** — Optional `HKCU\...\Run` launch at login (`--minimized`) restoring the last active Pipeline Mode straight into the system tray | OBJ-005 | Could | R2 | — (R2) |

## Scope

### MVP — the smallest set of Musts that proves the core value
- **CAP-001:** Hybrid 48 kHz Voice DSP Chain with both `Eco` (`nnnoiseless`) and `Max` (`DeepFilterNet3`) Denoiser Profiles, `0%–100%` Suppression Strength, VAD Noise Gate, Soft Limiter, and click-free Bypass Mode.
- **CAP-002:** 3-way Pipeline Mode (`OutboundOnly`, `InboundOnly`, `Bidirectional`), Adaptive Resampler clock-drift compensation, MMCSS `"Pro Audio"` thread boost, and switchable RX Channel Mode (`MonoCentered` | `DualStereo`).
- **CAP-003:** WASAPI Shared Low-Latency + optional feature-gated ASIO Audio Host Backends (selectable per endpoint so an ASIO XLR mic can route to a WASAPI Virtual Audio Cable), Virtual Audio Cable auto-badging, Feedback Loop Guard, and device hot-plug recovery.
- **CAP-004:** Mic Monitor (`"Hear Myself"`) with auto-off safety + Live Diagnostics Strip (dB meters, noise attenuation bar, latency `ms`, CPU RTF, XRun counter).
- **CAP-005:** Pure-Rust `eframe` compact GUI + collapsible Advanced Drawer, Windows System Tray Controller (0% GPU while hidden), and `%APPDATA%\noiseX\config.toml` persistence.
- **CAP-006:** `noisex-cli` offline WAV processor, RTF benchmark, and endpoint diagnostic utility.

### Should / Could (after the MVP — Release R2)
- **CAP-007 (Should):** Custom rebindable Global Keyboard Hotkeys (`global-hotkey`) for Bypass and TX Mute.
- **CAP-008 (Could):** Auto-start minimized with Windows (`--minimized` + Registry toggle in settings).

### Non-goals (explicitly out of scope)
- **Custom Windows kernel virtual audio driver (`.sys`):** `noiseX` uses existing user-installed Virtual Audio Cables (VB-Cable, VB-Cable A+B, VAC, Voicemeeter) rather than building/signing a kernel WDM driver.
- **Cross-platform macOS / Linux builds:** MVP targets Windows 10/11 exclusively (`WASAPI` + `ASIO` + Win32 tray).
- **Cloud voice processing, user accounts, or call recording:** Zero network sockets; live voice audio is never saved to disk or uploaded anywhere.
- **Acoustic Echo Cancellation (AEC):** Call apps (Zoom/Teams/Discord) already perform acoustic echo cancellation when speakers are used; `noiseX` focuses purely on stationary and transient background noise isolation.
- **DAW plugin formats (VST3 / CLAP / AU) or voice-changer / music effects:** Purpose-built strictly for system voice calls.

## Roadmap (named, not detailed)

| Release | Theme | Capabilities |
|---|---|---|
| **MVP (v1.0)** | Complete Windows bidirectional voice-call noise cancellation engine, dual neural profiles, WASAPI/ASIO routing, tray/GUI, and CLI test harness | CAP-001, CAP-002, CAP-003, CAP-004, CAP-005, CAP-006 |
| **R2 (v1.1)** | Quality-of-life desktop ergonomics & installer polish | CAP-007 (Global Hotkeys), CAP-008 (Auto-start with Windows), signed MSI/Winget package |

## Personas that change a design decision

| Persona | Top jobs-to-be-done | Capabilities they use |
|---|---|---|
| **Remote Call Professional ("Maya")** | Eliminate mechanical keyboard typing, AC fan noise, and noisy teammates' mics on 6 hours/day of Teams/Zoom/Meet calls without hurting laptop battery or installing bloated suites | CAP-001 (`Eco` & `Max`), CAP-002 (`Bidirectional`, `MonoCentered` RX), CAP-003 (WASAPI + VB-Cable + Loop Guard), CAP-004 (Mic Monitor), CAP-005 (Tray + compact GUI) |
| **Pro-Audio / Spatial Voice Caller ("Alex")** | Route an XLR condenser mic from a Focusrite/ASIO interface into Discord via VB-Cable while keeping incoming Discord spatial stereo voice panned left/right and monitoring exact latency/XRuns | CAP-001 (`Max` + Strength/Gate tuning), CAP-002 (`DualStereo` RX), CAP-003 (ASIO input + WASAPI output), CAP-004 (Live latency/RTF/XRun diagnostics), CAP-006 (`noisex-cli`) |

## Traceability rules

- Objective → capability → story → task. Every active release (MVP) capability must map to at least one story, and every story must map to a capability; deferred future-release capabilities (e.g., `R2`) carry `— (R2)` until promoted into scope via `state/change_requests.md`.
- Release membership of a story is inherited from its capability.
