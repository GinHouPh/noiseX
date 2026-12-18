---
tier: 2
role: architecture-blueprint
depends-on: foundation/brief.md · domain/capabilities.md · domain/user_stories.md · domain/domain_rules.md · domain/nfr.md · foundation/risks.md · foundation/research.md
feeds-into: architecture/module_map.md · architecture/data_model.md · architecture/security_model.md · implementation/backend_guide.md · implementation/infrastructure.md
owner: AI-generated in P4 · human-approved at Gate G2
authoring-guide: guides/architecture.md
updated: 2026-12-18
---

# System design

> AI instruction: This file defines the system's shape and is the architectural contract. Do not introduce components, patterns or integrations that are not described here without first appending an ADR to `state/decisions_log.md`.

---

## Coverage

Status values: `todo` · `done` · `n/a` (give the reason in the last column). "Where" is a heading anchor in this file (`#slug`) or `path#slug` relative to `.specs/`. Profile columns: ● required · ○ optional · – not expected.

<!-- coverage:start -->
| ID | Component | L | S | D | Status | Where / reason |
|---|---|:-:|:-:|:-:|---|---|
| ARCH-01 | Architecture overview | ● | ● | ● | done | #architecture-overview |
| ARCH-02 | Architectural style | ● | ● | ● | done | #architectural-style |
| ARCH-03 | System context | ● | ● | ● | done | #system-context |
| ARCH-04 | Containers | ○ | ● | ● | done | #containers |
| ARCH-05 | Components | – | ○ | ● | done | #components |
| ARCH-06 | Module / package map | ○ | ● | ● | done | architecture/module_map.md#modules |
| ARCH-07 | Layers | ○ | ● | ● | done | #layers |
| ARCH-08 | Domain map (DDD) | – | ○ | ● | n/a | Single cohesive desktop audio domain with one canonical glossary and no conflicting bounded contexts |
| ARCH-09 | Dependency rules | ○ | ● | ● | done | architecture/module_map.md#dependency-rules |
| ARCH-10 | Technology stack | ● | ● | ● | done | #technology-stack |
| ARCH-11 | Architecture decision records | ● | ● | ● | done | state/decisions_log.md#architecture-decisions-log-adr |
| ARCH-12 | Architecture principles | ○ | ● | ● | done | #architecture-principles |
| ARCH-13 | Quality attribute scenarios | ○ | ● | ● | done | #quality-attribute-scenarios |
| ARCH-14 | Trade-off analysis | ○ | ● | ● | done | #trade-off-analysis |
| ARCH-15 | Build vs buy | ○ | ● | ● | done | #build-vs-buy |
| ARCH-16 | Integration architecture | ○ | ● | ● | done | #integration-architecture |
| ARCH-17 | Event architecture | – | ○ | ○ | done | #event-architecture |
| ARCH-18 | Multi-tenancy | – | ○ | ○ | n/a | Single-user local Windows desktop application with no shared backend or tenant isolation needs |
| ARCH-19 | Scalability | ○ | ● | ● | done | #scalability |
| ARCH-20 | Resilience | ○ | ● | ● | done | #resilience |
| ARCH-21 | Caching | – | ○ | ● | n/a | Real-time streaming PCM pipeline with no query cache; neural weights preloaded once into memory at startup |
| ARCH-22 | Concurrency and threading | – | ○ | ● | done | #concurrency-and-threading |
| ARCH-23 | Offline and sync | – | ○ | ○ | done | #offline-and-sync |
| ARCH-24 | Extensibility / plugins | – | ○ | ○ | done | #extensibility |
| ARCH-25 | Technical debt register | ○ | ● | ● | done | state/known_issues.md#tech-debt |
| ARCH-26 | Architecture fitness functions | ○ | ● | ● | done | architecture/module_map.md#architecture-fitness-functions |
<!-- coverage:end -->

---

## Architecture overview

**noiseX** is a 100% offline, pure-Rust Windows real-time voice-call noise cancellation engine that captures audio from physical microphones and Virtual Audio Cables, removes stationary and transient background noise through a 48 kHz hybrid classical + neural DSP pipeline, and renders clean audio to Virtual Audio Cables or headphones for desktop call apps (Zoom, Teams, Discord, Meet). It ships as a lightweight five-crate modular monolith Cargo workspace producing `noiseX.exe` (compact `eframe`/`egui` GUI + Windows system tray) and `noisex-cli.exe` (offline WAV processor and benchmark harness).

Three core decisions define the system:
1. **Five-Crate Modular Monolith with Wait-Free Real-Time Plane (`ADR-002`):** Strict compile-time crate boundaries separate pure zero-allocation DSP (`noisex-dsp`) and lock-free SPSC/MMCSS audio transport (`noisex-audio`) from control-plane orchestration (`noisex-core`) and `egui`/tray UI (`noisex-app`).
2. **Dual Switchable Embedded Pure-Rust Neural Engines (`ADR-003`):** `Eco` (`nnnoiseless` RNNoise) and `Max` (`DeepFilterNet3` via `tract-onnx 0.23` + `realfft 3.5`) share a `10 ms` (`480`-sample @ `48 kHz`) zero-allocation `DenoiserStage` trait with delay-aligned wet/dry blending (`CR-003`).
3. **Per-Endpoint WASAPI/ASIO Bridging with PI Clock-Drift Control (`ADR-004`):** Independent input and output streams connect through `rtrb` SPSC ring buffers and a `rubato` `AdaptiveResampler` (`CR-004`) on Windows MMCSS `"Pro Audio"` worker threads so unsynchronized hardware and virtual-cable clocks run indefinitely with `0` XRuns.

## Architectural style

**Pattern:** Modular Monolith with Split Control Plane and Wait-Free Real-Time Data Plane (`ADR-002`).
**Communication:** In-process typed Rust commands (`mpsc::Sender<EngineCommand>`) and lock-free atomics (`AtomicU32`/`AtomicU64`/`AtomicBool`) for parameters & 60 Hz telemetry; wait-free `rtrb` SPSC ring buffers between OS audio callbacks and MMCSS DSP threads.
**Rendering:** Native immediate-mode GPU/CPU desktop GUI (`eframe`/`egui`) paired with Win32 notification-area `tray-icon` (`0` repaints/sec when hidden to tray).
**Why this style:** Meets hard real-time voice call budgets (`NFR-001` `≤ 25–35 ms`, `NFR-006` zero allocations/locks on callbacks, `NFR-005` `< 80 MB RAM`) while letting parallel AI sessions implement isolated crates without merge conflicts.
**Rejected:** Background Windows Service daemon + IPC WebView2 client (adds IPC serialization latency, session-0 audio visibility issues, and >120 MB WebView2 RAM overhead) and single flat crate (fails to isolate real-time DSP from blocking I/O).
**Change if:** Headless multi-session server/VDI deployment requires running the audio engine before interactive desktop login.  ADR: `ADR-002`  Reversibility: `costly-to-reverse`

## System context

```mermaid
flowchart LR
  caller(["Voice Call User / Power Audio User"]) -->|"Controls mode, profile, strength, Test Mic"| noisex[["noiseX Desktop Engine & CLI"]]
  hw_in(["Physical Mic / ASIO Interface"]) -->|"Raw mic PCM via WASAPI or ASIO"| noisex
  noisex -->|"Clean TX voice PCM via WASAPI"| vcab_a[("Virtual Audio Cable A (e.g. VB-Cable)")]
  vcab_a -->|"Selected as Call Mic"| call_app[["Desktop Call App (Zoom / Teams / Discord)"]]
  call_app -->|"Call Speaker routed to Cable B"| vcab_b[("Virtual Audio Cable B (e.g. VB-Cable B)")]
  vcab_b -->|"Noisy RX caller PCM via WASAPI"| noisex
  noisex -->|"Clean RX voice PCM via WASAPI or ASIO"| hw_out(["Physical Headphones / Speakers"])
  noisex <-->|"Atomic load/save config.toml"| appdata[("Windows Local AppData FS")]
```

| Actor / system | Direction | What crosses the boundary |
|---|---|---|
| `Voice Call User` / `Power Audio User` | Bidirectional | GUI mouse/keyboard interactions, System Tray menu actions, `noisex-cli` commands, visual dB meters & status |
| Physical Audio Hardware (Mic / Headphones / XLR Interface) | Input & Output | Real-time PCM audio frames (`16/24/32-bit` or `f32`, `44.1–96 kHz`) via Windows WASAPI or ASIO |
| Virtual Audio Cable Drivers (VB-Cable, VB-Cable A/B, VAC) | Input & Output | Real-time loopback PCM audio streams bridging `noiseX` and desktop voice-call applications via WASAPI |
| Desktop Voice-Call Apps (Zoom, Teams, Discord, Browser Meet) | Indirect via Virtual Cable | Reads denoised Outbound Pipeline (TX) audio from Virtual Cable A Output; writes noisy Inbound Pipeline (RX) audio to Virtual Cable B Input |
| Windows Local Filesystem (`%APPDATA%`, `%LOCALAPPDATA%`) | Read / Write | `%APPDATA%\noiseX\config.toml` settings (`≤ 64 KB`), rolling diagnostic logs (`noisex.log`), and offline CLI `.wav` files |

## Containers

```mermaid
flowchart TB
  subgraph proc_gui["noiseX.exe (Windows Desktop Process)"]
    ui("noisex-app: egui Window + Tray Controller") -->|"EngineCommand (mpsc)"| core("noisex-core: EngineController + RoutingValidator + ConfigStore")
    core -->|"AtomicU32/Bool params"| dsp_tx("MMCSS Worker: OutboundTx Pipeline")
    core -->|"AtomicU32/Bool params"| dsp_rx("MMCSS Worker: InboundRx Pipeline")
    dsp_tx -->|"Atomic telemetry"| ui
    dsp_rx -->|"Atomic telemetry"| ui
    core <-->|"Atomic temp+rename"| toml[("%APPDATA%/noiseX/config.toml")]
  end
  subgraph proc_cli["noisex-cli.exe (Verification & Benchmark CLI)"]
    cli("noisex-cli: clap Commands") -->|"Direct Rust API"| lib_core("noisex-dsp + noisex-audio + noisex-core")
    cli <-->|"Streaming 4096-frame PCM"| wav[("Local .wav Fixtures")]
  end
```

| Container | Technology | Responsibility | Scales by | State it holds |
|---|---|---|---|---|
| `noiseX.exe` (`noisex-app`) | Rust binary (`eframe 0.38`, `tray-icon 0.28`, `noisex-core`, `noisex-audio`, `noisex-dsp`) | Interactive desktop tray application hosting control UI, hot-plug supervisor, and up to 2 live real-time pipelines (`OutboundTx`, `InboundRx`) + `Mic Monitor` tee | Vertical per active audio channel (`1–3` MMCSS DSP worker threads) | Volatile `< 150 ms` PCM ring buffers, pre-allocated neural states, `EngineTelemetry` atomics |
| `noisex-cli.exe` (`noisex-cli`) | Rust CLI binary (`clap 4`, `hound 3.5`, `noisex-dsp`, `noisex-audio`, `noisex-core`) | Deterministic offline WAV denoising (`process`), RTF/latency CI assertions (`bench`), and endpoint diagnostics (`devices`) | Stateless single-run CLI process | Streaming `4096`-frame WAV chunk buffer and benchmark accumulators |
| `config.toml` Store | Local NTFS file (`%APPDATA%\noiseX\config.toml`) | Durable user configuration across restarts (`AppConfig` schema v1) | Single `< 4 KB` document (owned solely by `ConfigStore` in `noiseX.exe`) | Selected Pipeline Mode, EndpointRefs, and DSP parameters |

## Components

### `noiseX.exe`: Real-Time `AudioPipeline` Internal Components (`noisex-core` + `noisex-audio` + `noisex-dsp`)
- **Owns:** One unidirectional capture-to-render audio stream pair (`InputStream` → `input_ring` → `MmcssDspWorker` → `output_ring` → `OutputStream`), including its `AdaptiveResampler` (`CR-004`), 1 or 2 `DspChain` channel instances, and per-pipeline `PipelineTelemetry` atomics.
- **Does not own:** Cross-pipeline feedback validation (`RoutingValidator`), TOML disk persistence (`ConfigStore`), or GUI widget state (`noisex-app`).
- **Communicates with:** `cpal` OS audio callbacks via wait-free `rtrb` SPSC ring buffers; `EngineController` and `noisex-app` via wait-free `Ordering::Relaxed` atomics for real-time parameters/meters and a non-blocking lifecycle stop/error flag.
- **Scales by:** 1 dedicated MMCSS `"Pro Audio"` worker thread per active pipeline (`OutboundTx` = 1 mono channel; `InboundRx` = 1 channel in `MonoCentered` or 2 channels in `DualStereo`).

### `noiseX.exe`: `EngineController` & `RoutingValidator` (`noisex-core`)
- **Owns:** Pipeline lifecycle transitions (`WF-001`), `MicMonitorController` (`WF-002`, `DR-004` 60s/window-hide auto-off), `Feedback Loop Guard` (`DR-001`..`DR-003`), hot-plug `2 s` reconnect polling (`DR-009`), and `500 ms` debounced `ConfigStore` writes.
- **Does not own:** Sample-level DSP math (`noisex-dsp`) or `egui` immediate-mode rendering (`noisex-app`).
- **Communicates with:** Receives `EngineCommand` from `noisex-app` (GUI and System Tray threads); mutates atomic parameter blocks or spawns/stops `AudioPipeline` instances.
- **Scales by:** Single lightweight non-real-time control thread / poll loop.

## Layers

| Layer | Belongs here | Does not belong here | May depend on |
|---|---|---|---|
| **Presentation** (`noisex-app`, `noisex-cli`) | `egui` views, System Tray menu, ballistic meter smoothing, CLI argument parsing, WAV file CLI reporting | Domain loop-guard rules, direct `cpal` stream management, raw biquad/neural math | Application (`noisex-core`), shared types from Infrastructure/Domain |
| **Application** (`noisex-core`) | `EngineController`, `WF-001`/`WF-002` state machines, `RoutingValidator` (`DR-001`..`DR-003`), hot-plug supervisor, `ConfigStore` | `egui` widgets, Win32 `unsafe` MMCSS FFI, FFT/neural tensor execution | Infrastructure (`noisex-audio`), Domain (`noisex-dsp`) |
| **Infrastructure** (`noisex-audio`) | `cpal` WASAPI/ASIO enumeration & stream wrappers, `rtrb` SPSC rings, `rubato` `AdaptiveResampler` (`CR-004`), Win32 MMCSS thread priority | UI rendering, TOML config files, neural network inference | Domain (`noisex-dsp`) |
| **Domain DSP** (`noisex-dsp`) | `DspChain`, 80 Hz HPF, `Eco` (`nnnoiseless`) & `Max` (`DeepFilterNet3` `tract-onnx`) denoisers, `CR-003` wet/dry delay line, VAD Gate, Soft Limiter, `CR-001`/`CR-002` math | Any OS API, threads, mutexes, heap allocation on `process_frame`, files, or UI | *(none)* |

## Technology stack

| Layer | Choice | Fixed by human or proposed | Version policy | Why | Rejected alternative | ADR |
|---|---|---|---|---|---|---|
| Language & Toolchain | Rust (`x86_64-pc-windows-msvc`, 2021/2024 edition) | Fixed by human | Stable `1.87+`, pinned `Cargo.lock` | Deterministic memory, zero GC pauses, fearless real-time concurrency | C++20 + JUCE (GPL/commercial licensing cost & memory-safety burden) | `ADR-001` |
| Audio I/O Host | `cpal` (`Wasapi` default + feature-gated `Asio`) | Fixed by human (WASAPI + ASIO) | `0.18.x` (`0.18.2`) | Native pure-Rust WASAPI streams + optional Steinberg ASIO driver support | `portaudio-rs` (requires C `portaudio.dll` build & lacks modern WASAPI tweaks) | `ADR-004` |
| Windows Real-Time OS API | `windows` (`windows-rs` MMCSS & Win32 sync) | Proposed | `0.101.x` | Official Microsoft bindings for `AvSetMmThreadCharacteristicsW` `"Pro Audio"` & `Local\` single-instance mutex | `winapi` `0.3` (unmaintained legacy bindings) | `ADR-004` |
| Lock-Free Ring Buffers | `rtrb` | Proposed | `0.4.x` (`0.4.1`) | Wait-free, zero-allocation SPSC ring buffer purpose-built for audio callbacks | `crossbeam-channel` (MPMC allocations/atomics heavier than contiguous slice SPSC) | `ADR-004` |
| Sample Rate & Drift Conversion | `rubato` | Proposed | `5.1.x` (`5.1.1`) | Real-time zero-allocation asynchronous resampling with dynamic ratio control (`CR-004`) | `samplerate` (`libsamplerate` C FFI dependency) | `ADR-004` |
| `Eco` Neural Denoiser | `nnnoiseless` (`default-features = false`) | Fixed by human (pure-Rust neural) | `0.5.x` (`0.5.2`) | 100% safe pure-Rust RNNoise port, `10 ms` frame, `RTF < 0.02`, BSD-3-Clause | `rnnoise-sys` (C FFI build requirement) | `ADR-003` |
| `Max` Neural Denoiser | `tract-onnx` + `realfft` + embedded `DeepFilterNet3` ONNX | Fixed by human (`Both` profiles, Pure Rust) | `tract-onnx 0.23.x` (`0.23.11`), `realfft 3.5.x` | Actively maintained 2026 pure-Rust ONNX inference avoiding stale 2022 `deep_filter 0.2.5` crate and C++ `onnxruntime.dll` | `ort` (C++ DLL bloat) / `deep_filter 0.2.5` (unmaintained 2022 `tract` pin) | `ADR-003` |
| Classical DSP Filter | `biquad` + custom VAD Gate & Soft Limiter | Proposed | `0.6.x` (`0.6.0`) | `no_std` Direct Form II Transposed Butterworth 80 Hz HPF with zero allocations | Faust `.dsp` codegen (extra compiler dependency for < 150 lines of filter code) | `ADR-003` |
| Desktop GUI & Tray | `eframe` (`egui`) + `tray-icon` | Fixed by human (Pure-Rust GUI + Tray) | `eframe 0.38.x`, `tray-icon 0.28.x` | Single `< 25 MB` `.exe`, 60 FPS meters when open, `0%` GPU repaints when hidden to tray | Tauri WebView2 (>120 MB RAM) / `iced` (heavier custom Win32 tray hide/restore glue) | `ADR-005` |
| Config & Logging | `serde` + `toml` + `tracing` + `tracing-appender` | Proposed | `toml 0.8+`, `tracing 0.1` | Human-readable atomic `%APPDATA%\noiseX\config.toml` and non-blocking rolling logs | `rusqlite` SQLite (overkill C dependency for a single settings document) | `ADR-005` |
| CLI & WAV Verification | `clap` + `hound` | Proposed | `clap 4.5+`, `hound 3.5.x` | Pure-Rust CLI parser and streaming RIFF WAV reader/writer for `noisex-cli` | Manual WAV byte parsing | `ADR-002` |

## Architecture principles

| # | Principle | Why | Rules out |
|---|---|---|---|
| P1 | **Wait-free audio hot path (`DR-005`)** | Any heap allocation, mutex lock, or syscall on an audio callback causes call crackling under CPU load | `Mutex<DspChain>`, `Vec::push` growth, `println!`/`tracing::info!`, or `unwrap()` panics inside `cpal` callbacks and DSP frame loops |
| P2 | **Fixed 48 kHz internal DSP clock** | Both `nnnoiseless` and `DeepFilterNet3` strictly expect 48 kHz frames; normalizing at pipeline edges keeps DSP deterministic | Running multi-rate neural weights or branching sample-rate math inside `noisex-dsp` |
| P3 | **Pre-flight safety over runtime surprise (`DR-001`..`DR-004`)** | Acoustic feedback howls on headphones are physically painful and unacceptable in voice calls | Allowing overlapping virtual cables in `Bidirectional` mode or leaving `Mic Monitor` active when the window closes |
| P4 | **Independent pipeline fault isolation (`DR-009`)** | A loose headphone plug on RX must never mute the user's outbound microphone on TX during a live meeting | Sharing a single worker thread, lock, or combined stream lifecycle across `OutboundTx` and `InboundRx` |
| P5 | **100% offline & volatile live audio (`DR-006`)** | Voice calls carry sensitive private speech; zero sockets and zero disk recording eliminate privacy risk by construction | Pulling any HTTP/telemetry crate, auto-updating models over the internet, or writing debug WAV dumps inside `noiseX.exe` |
| P6 | **Unsafe FFI quarantined to one module (`T-005`)** | Pure-Rust memory safety is a primary product guarantee | `unsafe` blocks anywhere in `noisex-dsp`, `noisex-core`, `noisex-app`, or `noisex-cli` (`#![forbid(unsafe_code)]`) |

## Quality attribute scenarios

| NFR ID | Scenario (source → stimulus → environment → response → measure) | Satisfied by | Proven by test |
|---|---|---|---|
| `NFR-001` | Voice Call User → speaks into 48 kHz WASAPI mic routed to VB-Cable → active call (`Eco` or `Max`) → clean voice arrives at virtual cable → total added latency `≤ 25.0 ms` (`Eco`, `23.0 ms` nominal) / `≤ 35.0 ms` (`Max`, `33.0 ms` nominal) | `10 ms` DSP hop (`480` frames), low-latency WASAPI `192`-frame (`4.0 ms`) period request, `0 ms` immediate-wake `input_ring` + `5.0 ms` (`240`-frame) midpoint `output_ring` (`CR-005`) | `crates/noisex-cli/tests/bench_rtf.rs` |
| `NFR-002` | Independent hardware mic crystal (`+150 ppm`) & VB-Cable clock (`0 ppm`) → stream continuously for 60 min → normal Windows load → PI drift controller adjusts `rubato` ratio smoothly → ring fill stays within `±2.0 ms` with `0` unrecovered XRuns | `AdaptiveResampler` + `CR-004` PI controller (`±0.5%` ratio clamp) | `crates/noisex-audio/tests/drift_stability.rs` |
| `NFR-003` | Noisy call environment → stationary fan + transient keyboard clatter mixed with speech at `0 dB` SNR → `DspChain` at `100%` strength → noise suppressed while speech remains unclipped → `≥ 18.0 dB` noise floor attenuation, `0` NaNs, peak `≤ -0.1 dBFS` | `80 Hz` HPF + `nnnoiseless` / `DeepFilterNet3` + `VAD Gate` + `Soft Limiter` (`DR-007`) | `crates/noisex-dsp/tests/snr_quality.rs` |
| `NFR-004` | `Power Audio User` → runs `Bidirectional` (`TX` mono + `RX` `DualStereo` = 3 channels) in `Max` profile → background compiler/browser CPU load → MMCSS workers finish every `10 ms` hop ahead of deadline → single-channel RTF `≤ 0.05` (`Eco`) / `≤ 0.20` (`Max`) | Pre-planned `tract-onnx` runnable graph, zero-alloc scratch buffers, Windows MMCSS `"Pro Audio"` thread boost (`ADR-004`) | `crates/noisex-cli/tests/bench_rtf.rs` |
| `NFR-005` | `Voice Call User` → closes GUI window (`X`) during an active `Bidirectional` `Max` call → minimized to Windows system tray → audio continues seamlessly while UI stops drawing → working-set RAM `< 80 MB` and `0` UI repaints/sec (`0%` GPU) | `ViewportCommand::Visible(false)` gating `request_repaint` + bounded ring/model allocations (`ADR-005`) | `crates/noisex-app/tests/tray_idle_and_mem.rs` |
| `NFR-006` | Real-time callback / worker → processes 10,000 audio frames while user drags Suppression Strength & toggles Bypass → active streaming → zero allocator or lock stalls → `0` heap allocations and `0` mutex locks recorded | Pre-allocated `DspChain`, `rtrb` SPSC rings, `AtomicU32`/`AtomicBool` parameters (`DR-005`) | `crates/noisex-dsp/tests/realtime_no_alloc.rs` |
| `NFR-007` | Security auditor → inspects binary imports and runs active session inside filesystem/network sandbox → normal & error paths → no network sockets or audio files created → `0` `std::net` imports and `0` PCM bytes written to disk | `clippy.toml` disallowed network types, `deny.toml` crate bans, volatile-only rings (`DR-006`) | `crates/noisex-core/tests/privacy_fs_guard.rs` & CI `cargo deny` |
| `NFR-008` | `Voice Call User` → accidentally unplugs USB RX headphones during a `Bidirectional` call and plugs them back in 10s later → live call → TX mic keeps working uninterrupted; RX enters `degraded_device_lost` in `≤ 250 ms` and resumes `running` within `≤ 3.0 s` of replug | Isolated per-pipeline streams (`DR-009`) + `2 s` hot-plug reconnect watcher (`WF-001`) | `crates/noisex-core/tests/hotplug_recovery.rs` |
| `NFR-009` | Power loss / crash or manual bad edit → corrupts `%APPDATA%\noiseX\config.toml` → next `noiseX.exe` launch → corrupt file backed up to `config.toml.bak` and defaults loaded in `< 50 ms` without panic | `64 KB` bounded read, `toml::from_str` recovery handler, write-temp + atomic rename (`WF-004`) | `crates/noisex-core/tests/config_persistence.rs` |
| `NFR-010` | Keyboard-only / high-DPI Windows user → navigates all controls at `150%` DPI scale → compact GUI open → every control operable by keyboard with `≥ 4.5:1` contrast and explicit text+icon status badges | Centralized `DesignTokens` (`contracts/design_system.md`) + `egui` focus traversal | `crates/noisex-app/tests/theme_accessibility.rs` |
| `NFR-011` | CI pipeline → audits workspace dependency graph → every PR → `0` copyleft/unapproved licenses and `0` critical advisories | `deny.toml` (`cargo deny check licenses advisories bans`) + optional `--features asio` boundary | CI `cargo deny` check |
| `NFR-012` | Developer / CI → cold-starts `noiseX.exe` and runs workspace lint/coverage → Windows 10/11 → interactive tray/window ready in `< 800 ms`, `0` Clippy warnings, `≥ 80%` `dsp`/`core` test coverage | Embedded weights, lean dependency tree, `cargo clippy -D warnings` | CI workflow (`implementation/infrastructure.md`) |

## Trade-off analysis

**Decision 1:** `Max` Neural Inference Runtime (`ADR-003`)

| Criterion (weight) | Option A: `tract-onnx 0.23` + `realfft 3.5` (Pure Rust) | Option B: `ort` (C++ `onnxruntime.dll`) | Option C: Crates.io `deep_filter 0.2.5` (2022) |
|---|---|---|---|
| Pure-Rust compliance & single `.exe` (`30%`) | **5/5** — 100% Pure Rust, weights embedded | **1/5** — ships ~60 MB C++ DLLs | **4/5** — Pure Rust, legacy 2022 codebase |
| Maintenance & dependency hygiene (`25%`) | **5/5** — active Nov 2026 release | **4/5** — active FFI wrapper | **1/5** — unmaintained on crates.io since July 2022 |
| CPU RTF on 1–3 voice channels (`25%`) | **4/5** — fast CPU SIMD plans (`SPK-001` target `≤ 0.20`) | **5/5** — highly tuned C++/AVX kernels | **3/5** — older `tract` optimizer |
| Build & Windows portability (`20%`) | **5/5** — standard `cargo build` works anywhere | **2/5** — downloads/links external binaries | **2/5** — outdated dependency conflicts |
| **Weighted Result** | **4.75 / 5.0 (Selected)** | **2.95 / 5.0** | **2.60 / 5.0** |

**Result:** Option A (`tract-onnx 0.23.11` + `realfft 3.5.1`). **Would change if:** `SPK-001` shows `tract-onnx` cannot reach `RTF ≤ 0.20` even with DFNet3 low-latency weights on AVX2 CPUs.

---

**Decision 2:** Desktop GUI & Background Tray Stack (`ADR-005`)

| Criterion (weight) | Option A: `eframe 0.38` (`egui`) + `tray-icon 0.28` | Option B: Tauri v2 (`WebView2`) | Option C: `iced` + `tray-icon` |
|---|---|---|---|
| RAM & Hidden-Tray GPU (`NFR-005`, `35%`) | **5/5** — `< 80 MB` total, `0` repaints when hidden | **2/5** — WebView2 child processes exceed 120 MB | **4/5** — low RAM, slightly heavier retained state |
| 60 FPS Live Audio Meters (`30%`) | **5/5** — immediate-mode canvas ideal for dB meters | **4/5** — requires IPC bridge @ 60 Hz | **3/5** — message subscription boilerplate per tick |
| Pure-Rust Single Binary (`20%`) | **5/5** — zero external runtime prerequisites | **2/5** — depends on OS Edge WebView2 runtime | **5/5** — pure Rust |
| Accessibility & Styling Control (`15%`) | **4/5** — explicit custom theme tokens & keyboard tab order | **5/5** — HTML/ARIA | **4/5** — custom widgets |
| **Weighted Result** | **4.85 / 5.0 (Selected)** | **2.85 / 5.0** | **3.90 / 5.0** |

**Result:** Option A (`eframe`/`egui` + `tray-icon`). **Would change if:** Screen-reader Windows UI Automation (UIA) parity outweighs the `< 80 MB` pure-Rust single-binary constraint (`egui` includes AccessKit integration on Windows which we enable via `eframe` defaults).

## Build vs buy

| Capability | Build / adopt / reference only | Candidate and license | Maintenance health | Cost and lock-in | Exit path |
|---|---|---|---|---|---|
| Audio device & stream I/O | **Adopt** | `cpal 0.18.2` (`Apache-2.0`) | Active (Aug 2026) | $0; wrapped behind our `AudioBackend` trait | Replace `CpalAudioBackend` with direct `windows-rs` WASAPI COM implementation inside `noisex-audio` |
| Real-time SPSC queues & drift resampler | **Adopt** | `rtrb 0.4.1` & `rubato 5.1.1` (`MIT OR Apache-2.0`) | Active (Oct–Dec 2026) | $0; encapsulated inside `noisex-audio` | Swap internal ring/resampler structs without changing `noisex-core` |
| `Eco` Neural Denoiser | **Adopt** | `nnnoiseless 0.5.2` (`BSD-3-Clause`) | Stable (Dec 2025) | $0; behind `DenoiserStage` trait | Swap in custom GRU weights or alternative `DenoiserStage` |
| `Max` Neural Denoiser | **Build wrapper + Adopt runtime/weights** | `tract-onnx 0.23.11` (`MIT/Apache-2.0`) + `realfft 3.5.1` (`MIT`) + `DeepFilterNet3` ONNX (`MIT/Apache-2.0`, referencing `libDF` STFT/ERB math) | Active (Nov 2026) | $0; standard ONNX format prevents runtime lock-in | Swap `tract-onnx` for `burn`/`candle` behind `DenoiserStage` |
| Dual-Pipeline Routing, PI Drift Control, Loop Guard, VAD Gate, Limiter | **Build** | Internal crates (`noisex-dsp`, `noisex-core`, `noisex-audio`) | Project-owned | $0; core product differentiator | Full source ownership |
| Tray & Desktop GUI | **Adopt framework + Build views** | `eframe 0.38.1` & `tray-icon 0.28.0` (`MIT OR Apache-2.0`) | Active (Dec 2026) | $0; isolated in `noisex-app` | Replace `noisex-app` binary while keeping `noisex-core` untouched |
| Virtual Audio Cable Driver | **External user prerequisite** | VB-Cable / VB-Cable A+B / VAC | Mature ecosystem | $0 for single VB-Cable; vendor-agnostic detection | Any Windows WASAPI loopback driver works without code changes |

## Integration architecture

| System | Direction | Protocol | Auth | Data | Rate limits | Failure behavior (open or closed, retry, fallback) | Test double | Contract |
|---|---|---|---|---|---|---|---|---|
| Windows WASAPI Audio Engine (`AudioSes.dll` / `MMDevAPI`) | Bidirectional (in-process COM via `cpal` / `windows-rs`) | Win32 COM (`IAudioClient` / `IMMDeviceEnumerator`) | Local Windows User Session | Real-time `f32`/`i16` PCM audio buffers + endpoint metadata | Hardware sample clock (`44.1–96 kHz`) | **Fail closed per pipeline (`DR-009`):** transition affected pipeline to `degraded_device_lost` (`≤ 250 ms`), poll every `2 s` up to `5 min`, never crash sibling pipeline | `MockAudioBackend` (`crates/noisex-audio/src/mock.rs`) | `contracts/api_contracts.md` → Integrations |
| Windows MMCSS Scheduler (`Avrt.dll`) | Outbound OS syscall (`windows-rs`) | Win32 `AvSetMmThreadCharacteristicsW("Pro Audio")` | Local User Token | Thread priority handle | 1 call per pipeline start/stop | **Fail open with warning:** if OS denies MMCSS boost, log `WARN` and run DSP worker on `AboveNormal` OS thread so audio still works | No-op `MmcssGuard` stub in unit tests | `contracts/api_contracts.md` → Integrations |
| Steinberg ASIO COM Drivers (ASIO4ALL / XLR vendor DLLs) | Bidirectional (optional `--features asio` via `cpal`) | In-process ASIO COM interface | Local User Session | Multi-channel low-latency PCM buffers | Single ASIO driver per process (`DR-003`) | **Fail closed pre-start:** `DR-003` blocks multi-ASIO conflicts; missing driver returns `ERR_ASIO_UNAVAILABLE` and falls back to `Wasapi` | `MockAudioBackend` simulating ASIO endpoints & `DR-003` conflicts | `contracts/api_contracts.md` → Integrations |
| Virtual Audio Cable Endpoints (VB-Cable / VAC / Voicemeeter) | Bidirectional via WASAPI | Standard Windows WASAPI capture/render endpoints | Local User Session | 48 kHz clean TX voice or noisy RX caller PCM | Hardware/OS audio period | **Fail closed on loop (`DR-001`, `DR-002`):** block feedback loops pre-start; show VB-Cable install hint if 0 virtual cables exist on first run | Virtual-cable fixtures in `MockAudioBackend` (`CABLE-A`, `CABLE-B`) | `contracts/api_contracts.md` → Integrations |
| Local Windows Filesystem (`%APPDATA%` / `%LOCALAPPDATA%` / CLI `.wav`) | Local Read/Write | Win32 NTFS file I/O (`std::fs`, `hound`) | NTFS per-user ACL | `config.toml` (`≤ 64 KB`), `noisex.log` (`≤ 15 MB`), CLI `.wav` (`≤ 1 GB` streamed) | `500 ms` config save debounce; `15 MB` rolling log cap | **Recoverable fallback:** corrupt `config.toml` backed up to `.bak` + safe defaults (`WF-004`); CLI I/O errors return exit code `2` | Tempdir sandbox (`tempfile` crate) | `contracts/database_schema.md` & `contracts/api_contracts.md` |

## Event architecture

All events are strictly **in-process** across threads (`0` external message brokers):

| Event | Producer | Consumers | Payload schema | Guarantee and ordering | Idempotency key | Dead-letter handling |
|---|---|---|---|---|---|---|
| `EngineCommand` | `noisex-app` (`egui` UI thread & `tray-icon` callback) | `EngineController` (`noisex-core`) | `contracts/api_contracts.md` → `EngineCommand` enum | Bounded `mpsc::SyncSender` (cap `64`), FIFO per producer | Full target state carried per command (e.g. `SetBypass(bool)`, `SetMode(PipelineMode)`) | If queue full during rapid slider drag, atomic parameter writes still apply latest value; non-blocking UI toast on control timeout |
| `AudioWakeSignal` | `cpal` Capture Callback (`noisex-audio`) | `MmcssDspWorker` thread | Lock-free `AtomicBool` ready flag + thread `unpark()` | Coalescing wake signal (at-least-once wake per available ring chunk) | Stateless wake notification | Worker checks `input_ring.slots()` directly on wake; immune to spurious/missed wakes via `2 ms` park timeout |
| `StreamFaultEvent` | `cpal` Stream Error Callback / Worker | `EngineController` hot-plug supervisor | `(PipelineId, EngineErrorCode)` via bounded lock-free `rtrb` / `SyncSender` (`try_send`) | Non-blocking (`try_send` never stalls callback) | `(pipeline_id, status_epoch)` | Duplicate fault events while already in `degraded_device_lost` are ignored idempotently |

## Scalability

| Container | Expected load and growth | First bottleneck | Scales by | Change needed at 10× | Trigger metric |
|---|---|---|---|---|---|
| `noiseX.exe` (`noisex-app` + `noisex-core`) | `1` TX mono stream + `1` RX mono or stereo stream (`1–3` total 48 kHz channels) on 1 local desktop PC | Single-core SIMD throughput of `DeepFilterNet3` (`Max` profile) when running 3 concurrent channels (`3 × 0.20 = 0.60` core RTF) | Spawning 1 dedicated MMCSS worker thread per pipeline (`OutboundTx` on Thread 1, `InboundRx` on Thread 2) across multi-core CPUs | For `10+` simultaneous multi-track conference channels (out of scope for desktop calls), batching STFT/ONNX tensor inference across channels (`[B, T, F]`) | Single-pipeline `dsp_rtf > 0.70` or `xrun_count > 0` |
| `noisex-cli.exe` | Single WAV file up to `1 GB` (~3 hours stereo 48 kHz) | Sequential single-thread neural frame loop | Streaming `4096`-frame fixed-memory chunks (`O(1)` RAM regardless of WAV length) | Multi-file parallel batch flag (`rayon`) if used on large audio datasets | CLI RAM `> 80 MB` or batch duration |

## Resilience

| Dependency / failure | Timeout | Retry (backoff, limit) | Circuit breaker | Fallback or degraded mode | User sees | Recovery target |
|---|---|---|---|---|---|---|
| Active USB/Bluetooth Audio Endpoint unplugged (`AUDCLNT_E_DEVICE_INVALIDATED`) | `250 ms` fault detection | Poll endpoint list every `2.0 s` up to `150` tries (`5 min`) | Stops polling after `5 min` → `stopped` | Affected pipeline enters `degraded_device_lost`; sibling pipeline continues uninterrupted (`DR-009`) | Amber status badge + `"Audio device disconnected — waiting to auto-reconnect"` + tray tooltip | `≤ 3.0 s` after physical replug (`NFR-008`) |
| Endpoint locked in WASAPI Exclusive Mode by another app | Immediate COM failure (`< 100 ms`) | Manual user retry (`Start` button) | None | Pipeline transitions `starting → error`; cleans up partial streams | Actionable error banner (`ERR_ENDPOINT_OPEN_FAILED`) | Immediate on user retry once lock clears |
| Windows denies MMCSS `"Pro Audio"` thread boost | Immediate syscall return | None (1 attempt per stream start) | None | Worker continues on standard high-priority Rust thread | Continues running normally (logged at `WARN`) | `0 ms` (graceful degradation) |
| Corrupted `%APPDATA%\noiseX\config.toml` | `< 50 ms` startup parse | None (single atomic recovery) | None | Copies corrupt file to `config.toml.bak` and boots with factory `AppConfig::default()` (`WF-004`) | Dismissible info banner (`ERR_CONFIG_CORRUPT`) | `< 50 ms` at startup (`NFR-009`) |
| `Mic Monitor` playback headphone failure | Immediate open/stream error | None (safety-first: never auto-restart self-monitor unexpectedly) | Forces `MicMonitor` → `off` | Active TX Virtual Audio Cable stream continues undisturbed (`US-008` Negative AC) | Toast banner (`ERR_MONITOR_OPEN_FAILED`), `"Test Mic"` toggle resets to off | Immediate |

## Concurrency and threading

**Model:** Dedicated per-pipeline OS real-time threads + wait-free SPSC ring buffers + single UI/control loop (`ADR-002`, `ADR-004`).
- **Thread Topology (at peak `Bidirectional` load):**
  1. **Main Win32 / `eframe` UI & Tray Thread:** Runs Win32 event loop, draws `egui` at 60 FPS *only* when viewport is visible (`0` repaints when hidden), handles `tray-icon` menu events, sends `EngineCommand` messages, and reads `EngineTelemetry` atomics.
  2. **`EngineController` Supervisor Thread (`noisex-core`):** Processes `EngineCommand` queue, runs `RoutingValidator`, opens/closes `cpal` streams off the UI thread (so slow driver open never freezes the UI), runs `2 s` hot-plug reconnect timer and `60 s` `Mic Monitor` auto-shutoff timer, and flushes `500 ms` debounced `config.toml` writes.
  3. **`cpal` Capture & Render Callback Threads (`noisex-audio`):** Managed by Windows WASAPI / ASIO drivers (`2–4` OS audio threads). Strictly push/pop `f32` slices on `rtrb` SPSC rings and set atomic wake/XRun counters (`DR-005`).
  4. **MMCSS DSP Worker Threads (`1` for `OutboundTx`, `1` for `InboundRx`):** Pinned to `"Pro Audio"` priority. Each worker exclusively owns its `AdaptiveResampler` and `DspChain` structs (`!Sync` local ownership—zero mutexes needed!), reading continuous DSP knobs from a shared `Arc<AtomicDspParams>` (`AtomicU32` float bits + `AtomicBool` flags) at the top of each `10 ms` frame.
- **Shared state rules:** Zero `Mutex` or `RwLock` sharing between real-time threads (`3`, `4`) and non-real-time threads (`1`, `2`). All real-time data flows over `rtrb` SPSC queues; all continuous knobs and meters use `core::sync::atomic` (`Ordering::Relaxed` for independent scalar meters/knobs, `Ordering::Acquire`/`Release` for lifecycle state transitions).
- **Contested writes:** `config.toml` has exactly one writer (`ConfigStore` inside `EngineController` thread), eliminating concurrent file write races (`DR-008` enforces single app process).

## Offline and sync

| Works offline | Local storage | Queued writes | Sync protocol | Conflict rule | User sees |
|---|---|---|---|---|---|
| **100% of product functionality** (`CAP-001`..`CAP-006`) works permanently air-gapped offline | `%APPDATA%\noiseX\config.toml` (settings) + embedded binary neural weights (`include_bytes!`) | `500 ms` trailing-debounce in-memory dirty flag flushed atomically via temp file + NTFS rename | None — zero cloud sync by design (`DR-006`, `NFR-007`) | Single local writer (`DR-008` single-instance guard); last user edit wins | Instant local operation with zero sign-in, network spinner, or offline degradation |

## Extensibility

| Extension point | Interface and version | Sandbox and permissions | Discovery and loading | Compatibility promise |
|---|---|---|---|---|
| Neural / Classical Denoiser Engines (`crates/noisex-dsp/src/denoiser.rs`) | `pub trait DenoiserStage: Send` (`process_frame_48k(&mut self, frame: &mut [f32; 480]) -> f32`, `latency_samples(&self) -> usize`, `reset(&mut self)`) | Compiled Pure-Rust trait `#![forbid(unsafe_code)]`, zero-alloc contract enforced by `realtime_no_alloc` test | Static compile-time enum dispatch (`DenoiserEngine::Eco` / `DenoiserEngine::Max`) — avoids dynamic `.dll` plugin ABI hazards | Internal workspace trait v1; new pure-Rust models (e.g., `DeepFilterNet4`) drop in as a new enum variant |
| Audio Driver Backends (`crates/noisex-audio/src/backend.rs`) | `pub trait AudioBackend: Send` (`list_endpoints`, `open_input_stream`, `open_output_stream`) | Quarantined inside `noisex-audio` | Compile-time host registry (`Wasapi`, optional `#[cfg(feature = "asio")] Asio`, and test `MockAudioBackend`) | Internal workspace trait v1; allows adding future Windows Audio Graph or macOS/Linux backends in R3+ without touching `noisex-core` or `noisex-dsp` |

---

## Supporting design

### Key patterns

| Pattern | Applied to | Reason |
|---|---|---|
| **Wait-Free SPSC Pipe & Filter** | `cpal` Capture → `rtrb` → MMCSS Worker → `rtrb` → `cpal` Render | Decouples arbitrary driver callback buffer sizes (`64–512` frames) and mismatched clocks from fixed `480`-sample (`10 ms`) 48 kHz neural frames without locks |
| **Atomic Parameter Block (`Arc<AtomicDspParams>`)** | UI slider drags → active `DspChain` | `f32::to_bits()` stored in `AtomicU32` updates Suppression Strength, Gate threshold, and Bypass in `< 10 ns` with zero contention |
| **Dual Pre-Allocated Hot-Swap (`Eco` + `Max`)** | `DspChain` profile switching (`US-001`, `ISSUE-003`) | Pre-allocates both `Eco` and `Max` states at pipeline start so mid-call profile switching violates neither `DR-005` (no real-time alloc) nor endpoint continuity |
| **Write-Temp + Atomic Rename** | `ConfigStore::save` (`%APPDATA%\noiseX\config.toml`) | Prevents half-written corrupt TOML files if Windows shuts down mid-save (`NFR-009`) |

### Core data flow

```text
1. User selects PipelineMode = Bidirectional, Profile = Max, Strength = 85%, and clicks "Start Engine" in noisex-app.
2. UI sends EngineCommand::StartEngine over mpsc channel to EngineController (noisex-core).
3. EngineController invokes RoutingValidator::validate(&config):
   - Verifies all 4 endpoints exist (TX Mic, TX Cable-A, RX Cable-B, RX Headphones).
   - Verifies DR-001 (Cable-A != Cable-B), DR-002 (no self-loop), and DR-003 (<= 1 ASIO driver).
4. For each active pipeline (OutboundTx and InboundRx):
   a. Pre-allocates input_ring & output_ring (rtrb, 8192 samples/ch), AdaptiveResampler (rubato), and DspChain (Eco + Max pre-warmed).
   b. Spawns MMCSS "Pro Audio" worker thread owning AdaptiveResampler + DspChain + ring endpoints.
   c. Opens cpal input capture stream and output render stream via AudioBackend.
5. Every ~2.5–10 ms during live voice call:
   a. Capture callback pushes raw PCM into input_ring and signals AudioWakeSignal.
   b. MMCSS worker wakes, resamples to 48 kHz using PI drift ratio (CR-004), runs 80 Hz HPF -> DFNet3 + CR-003 wet/dry delay blend -> VAD Gate -> Soft Limiter (DR-007), pushes clean frames to output_ring, and writes dBFS/latency/RTF atomics (CR-002, CR-005).
   c. Render callback pops exact frame count from output_ring to Virtual Cable A (TX) or Headphones (RX).
6. When visible, egui reads EngineTelemetrySnapshot atomics at 60 Hz to draw smooth dB meters; when closed to tray, viewport hides with 0 repaints/sec while step 5 continues uninterrupted.
```

### Async jobs

| Job | Trigger | Worker | Retry strategy |
|---|---|---|---|
| Hot-plug endpoint reconnect watcher | `StreamFaultEvent(DeviceInvalidated)` (`WF-001`) | `EngineController` timer tick (`noisex-core`) | Every `2.0 s` up to `150` attempts (`5 min`), then transitions to `stopped` |
| `Mic Monitor` safety auto-shutoff | `EnableMicMonitor` (`WF-002`, `DR-004`) | `EngineController` timer + UI close hook | Fires deterministically at `60.0 s` or immediately on `WindowHiddenToTray` |
| Debounced `config.toml` flush | Any persisted setting mutation | `EngineController` timer tick | Trailing `500 ms` debounce; logs `WARN` and retries once after `2 s` if file locked by antivirus |

### Cross-cutting design

| Concern | Approach |
|---|---|
| Configuration and secrets | Pure local TOML in `%APPDATA%\noiseX\config.toml` (`AppConfig` schema v1); zero secrets or credentials exist (`security_model.md`) |
| Error handling and idempotency | `thiserror` typed domain/audio errors in library crates (`EngineError`); every `EngineCommand` carries target state idempotently; zero `unwrap()`/`expect()` in production runtime paths |
| Logging, metrics, tracing | `tracing` + `tracing-appender` non-blocking rolling file logger in `%LOCALAPPDATA%\noiseX\logs\noisex.log` (`3 × 5 MB`); strictly forbidden on real-time audio threads (`DR-005`) and never logs audio samples (`DR-006`) |
| Internationalization and time zones | Centralized `en-US` UI string constants (`noisex-app::ui::strings`); UTC ISO-8601 timestamps in diagnostic log lines |
| Feature flags | Compile-time Cargo feature `asio` (`--features asio`, `ADR-004`, `A-005`) gating `cpal/asio` |
| Audit trail | Local diagnostic lifecycle events (`PipelineStarted`, `PipelineDegraded`, `ConfigRecovered`) logged with structured fields |

### Services and platforms

- **Target OS:** Windows 10 (21H2+) and Windows 11 (`x86_64-pc-windows-msvc`).
- **Subsystem configuration:** `noisex-app` compiles with `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so launching `noiseX.exe` in release builds never flashes an unwanted black `cmd.exe` console window behind the compact GUI/tray.

### AI / ML and agent components

- **Models:**
  1. `Eco`: `nnnoiseless 0.5.2` (pure-Rust RNNoise GRU + bark-band Wiener mask, `480`-sample = `10 ms` frame @ `48 kHz`, ~180 KB embedded weights, `RTF ≤ 0.05`).
  2. `Max`: `DeepFilterNet3` (`enc.onnx` + `erb_dec.onnx` + `df_dec.onnx` executed via pure-Rust `tract-onnx 0.23.11` typed runnable plans + `realfft 3.5.1` STFT/ISTFT, `960`-sample `20 ms` window / `480`-sample `10 ms` hop @ `48 kHz`, ~8.5 MB embedded weights, `RTF ≤ 0.20`).
- **Evaluation & Guardrails:** Verified deterministically against noisy speech WAV fixtures in `noisex-cli process` & `noisex-dsp/tests/snr_quality.rs` (`NFR-003` `≥ 18.0 dB` noise floor attenuation); outputs bounded by `DR-007` (`!is_nan()`, Soft Limiter `[-1.0, 1.0]`); zero generative prompts, zero external model calls, and instant fallback to `Eco` or `Bypass Mode` at user command.
