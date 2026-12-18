---
tier: 0
role: source-of-truth
owner: human (AI drafts from the goal statement, human approves at Gate G1)
triggers-regen: all tiers below
updated: 2026-12-18
---

# Product brief

> AI instruction: This is the root source of truth. Do not infer requirements that are not stated here. Draft it from the human's goal statement in P0–P2, mark every inferred item `[ASSUMED]` and copy it to `foundation/assumptions.md`. Ask the human only for what cannot be inferred or what is expensive to get wrong (see `agents/human_gates.md`). Every downstream spec derives from this file.

---

## Project control (decided at P0)

| Setting | Value | Notes |
|---|---|---|
| **Profile** | `Standard` | Score 6/12: Scope breadth (1) + Novelty (1) + Integrations (1) + Data sensitivity (0) + Real-time performance (2) + Interface complexity (1) |
| **Autonomy level** | `A2` | Gated (default): human confirms at G1 (Scope), G2 (Architecture), G3 (Baseline), and G4 (Release) |
| **Mode now** | `Build` | Mirrored in `state/current_state.md` (`baseline/v1` frozen) |
| **Human attention budget** | 3 gate interactions before Build (`G1`, `G2`, `G3`) | Questions batched per `agents/human_gates.md` |
| **Cost / time budget** | $0 paid cloud/services (100% local open-source stack) `[ASSUMED: A-006]` | Local developer workstation execution |
| **Change tolerance** | Auto-approve internal changes ≤ 1 task with zero scope or contract impact | Governed by `state/change_requests.md` |

---

## What it is

**Product name:** noiseX

**Description:** A Windows-native, real-time voice-call noise cancellation desktop engine written in Pure Rust. It captures audio from physical microphones and/or virtual audio cables (such as VB-Cable), removes background steady and transient noise using a hybrid DSP + neural voice-isolation chain, and outputs clean voice audio to virtual cables or physical headphones for use inside desktop voice-call apps (Zoom, Teams, Discord, Meet, VoIP). Users can run Outbound (TX mic), Inbound (RX incoming call audio), or Bidirectional (TX + RX) pipelines from a lightweight Windows system tray app and compact `egui` control window.

**Goal statement (verbatim from the human):**
> I am planning to build a Noise Cancellation Engine for Desktop Sound systems in Pure Rust and any audio programming language if necessary. It must use sound drivers such as VC cable or ASIO4ALL so inputs are fetch to the Engine, Engine DSP processes and output to the available sound devices.
>
> Meant for Voice calls inside system only
>
> Direction: All three, choosable by user from settings
> Noise types & DSP approach: Hybrid DSP + pure-rust neural model
> Target OS: Windows only (WASAPI + VB Cable/ASIO)
> FOrm Factor: Lightweight system tray + Small pure-Rust GUI
> Neural profiles: Both
> RX: Switchable
> ASIO scope: sure

## The problem it solves

Desktop voice calls suffer from two directions of noise: mechanical keyboards, fans, hum, and room clatter leaking into the user's own microphone (Outbound TX), and uncleaned background noise coming from other participants' microphones into the user's headphones (Inbound RX). Existing solutions are either locked to specific GPU hardware (NVIDIA Broadcast), require paid cloud-tethered accounts and bloated Electron/WebView runtimes (Krisp), or require fragile manual VST host chains (Equalizer APO) that lack drift compensation across virtual cables and offer no simple bidirectional tray control. `noiseX` provides a zero-account, low-latency, pure-Rust desktop engine purpose-built for Windows voice calls.

## Business context

| Item | Answer |
|---|---|
| Business model / why it matters | Local desktop utility / engineering product eliminating cloud dependencies, GPU vendor lock-in, and background bloat during daily voice calls `[ASSUMED: A-007]` |
| Target market and size | Windows desktop remote workers, developers, streamers, and Discord/VoIP callers using virtual audio cables or USB/XLR audio interfaces |
| Competitors or alternatives | Krisp (paid/account + heavy client), NVIDIA Broadcast (RTX GPU lock-in), Equalizer APO + RNNoise VST (Outbound-only, brittle on Windows updates), SteelSeries Sonar (gaming suite bloat) |
| Build vs. buy conclusion | **Hybrid build + adopt:** Build the real-time multi-pipeline routing engine, clock-drift compensation, feedback-loop guard, DSP chain orchestration, and tray/GUI in Pure Rust; adopt permissive open-source Rust crates (`cpal`, `rtrb`, `rubato`, `nnnoiseless`, `tract-onnx` + `DeepFilterNet3`, `eframe`, `tray-icon`) and external virtual audio cable drivers (VB-Cable / VAC). |

## Who uses it (stakeholders)

| Role | Core need | Decision power |
|---|---|---|
| **Voice Call User** | Clean outbound mic audio and/or inbound call audio with imperceptible latency, zero crackling, and instant tray/GUI control | End user |
| **Power Audio User** | Select ASIO or WASAPI host, tune buffer sizes, switch `Eco`/`Max` neural models, preserve stereo panning on spatial calls, and run `noisex-cli` diagnostics/benchmarks | End user (advanced settings & CLI) |
| **Project Owner / Sponsor** | Approves scope, architecture, baseline, and release readiness | Approves Gates G1–G4 |

## Objectives and success metrics

| ID | Objective | Metric | Target | How measured | Priority |
|---|---|---|---|---|---|
| OBJ-001 | Imperceptible voice-call latency | End-to-end added pipeline latency (input capture → DSP → drift buffer → output render) | ≤ 25 ms in `Eco` profile; ≤ 35 ms in `Max` profile (at 48 kHz WASAPI low-latency) | Automated loopback / CLI timestamp latency benchmark and live telemetry | Must |
| OBJ-002 | Glitch-free continuous call stability | Audio buffer underruns/overruns (XRuns) across two independent clock domains | 0 unrecovered XRuns and bounded drift buffer (±2 ms) over a 60-minute continuous dual-stream soak test | Soak test harness + live atomic XRun counter | Must |
| OBJ-003 | Effective stationary & transient voice noise suppression | Noise attenuation (SNR improvement) without clipping speech | ≥ 18 dB background noise floor reduction on noisy voice WAV test suite (`Eco` & `Max`), 0 NaN/clipped samples | Offline `noisex-cli` WAV evaluation harness on fixture suite | Must |
| OBJ-004 | Lightweight CPU & memory footprint | Steady-state CPU real-time factor (RTF) and RAM usage | RTF ≤ 0.05 (`Eco`) and ≤ 0.20 (`Max`) per mono 48 kHz stream on modern x86_64 CPU; < 80 MB RAM; ~0% GPU when minimized to tray | `noisex-cli bench` + Windows Process stats during soak test | Must |
| OBJ-005 | Safe, foolproof virtual-cable routing | Feedback loop prevention & first-time verification | 100% of self-looping TX/RX device combinations blocked before stream start; built-in `"Hear Myself"` Mic Monitor works in ≤ 2 clicks `[ASSUMED: A-002]` | Domain rule unit tests + manual UAT checklist | Must |

Success criteria must be **measurable**. These feed `operations/release_plan.md` §6 (goal scorecard).

## Non-negotiable constraints

- [x] **Pure Rust core:** 100% of DSP, neural inference, resampling, ring buffers, configuration, and UI must be written in Rust (OS/driver FFI allowed only at Windows COM/WASAPI/MMCSS and optional Steinberg ASIO SDK boundaries).
- [x] **Windows 10 / 11 (x86_64) target:** Must natively support WASAPI Shared Low-Latency (for VB-Cable and standard mics/headsets) and feature-flagged ASIO (for ASIO4ALL / XLR interfaces) `[ASSUMED: A-006]`.
- [x] **Hard real-time audio safety:** Zero heap allocations, zero mutex locks (`Mutex`/`RwLock`), zero file/network I/O, and zero blocking syscalls inside real-time audio callbacks.
- [x] **100% offline & private:** Voice audio is processed strictly in volatile memory; zero network calls, zero telemetry uploads, and zero persistent audio recording during normal call operation.
- [x] **Permissive open-source dependencies:** Runtime Rust dependencies restricted to permissive licenses (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `MPL-2.0` if applicable); ASIO SDK gated behind an optional Cargo feature flag (`asio`) due to Steinberg SDK redistribution rules `[ASSUMED: A-005]`.

## Tech stack (fixed decisions only)

| Layer | Choice | Reason |
|---|---|---|
| Language(s) | Rust (2021 / 2024 edition Cargo workspace) | Mandated by goal; deterministic memory, zero GC pauses, fearless concurrency |
| Audio I/O & OS | `cpal` + `windows` (`windows-rs`) | Native WASAPI + optional ASIO device streams, plus Windows MMCSS `"Pro Audio"` thread priority |
| Real-time Transport | `rtrb` (lock-free SPSC ring buffer) + `rubato` (adaptive resampler) | Bridges independent hardware/virtual-cable sample rates and compensates clock drift without allocations |
| Hybrid DSP & Neural | `biquad` + `nnnoiseless` (RNNoise) + `tract-onnx`/`realfft` (`DeepFilterNet3`) | 100% pure-Rust classical filtering + dual switchable neural voice denoisers (`Eco` and `Max`) |
| Persistence | Local TOML file (`%APPDATA%\noiseX\config.toml` via `serde` + `toml`) | Lightweight desktop settings persistence; no SQL database needed |
| Frontend / Tray | `eframe` (`egui`) + `tray-icon` | Pure-Rust compact desktop UI + native Windows system tray with 0% GPU cost when hidden |
| Verification CLI | `noisex-cli` (`clap` + `hound`) | Offline WAV processing, RTF benchmarking, and device diagnostic tool |

## Out of scope (this release)

- Building or signing a custom Windows kernel virtual audio driver (`.sys` WDM/WaveRT) — `noiseX` interoperates with existing user-installed virtual audio drivers (VB-Cable, VB-Cable A+B, VAC, Voicemeeter).
- macOS (CoreAudio / BlackHole) and Linux (PipeWire / ALSA) support.
- Music mastering effects, pitch shifting, voice changers, or multi-band DAW plugins (VST3/CLAP).
- Acoustic Echo Cancellation (AEC) for open loudspeaker-to-mic bleed (voice call platforms like Teams/Zoom/Discord handle endpoint AEC, and `noiseX` targets virtual-cable call isolation).
- Global keyboard hotkeys and Windows Registry auto-start on boot (deferred to R2 / v1.1 polish `[ASSUMED: A-002]`).
- Cloud sync, user accounts, or telemetry servers.

## Team and resources

| Item | Answer |
|---|---|
| Humans available and roles | Project Owner / Approver (Windows desktop machine with audio endpoints & virtual cables for live call UAT) |
| Agent sessions / models available | AI coding & planning agents operating under `.specs` coordination protocol |
| Tools, accounts, access to be provided by humans | Rust toolchain (`rustup`, MSVC build tools on Windows), VB-Cable (and second virtual cable for Bidirectional live test), optional Steinberg ASIO SDK directory (`CPAL_ASIO_DIR`) + ASIO4ALL for ASIO backend verification |
