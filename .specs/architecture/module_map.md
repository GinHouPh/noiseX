---
tier: 2
role: module-boundaries-and-path-ownership
depends-on: architecture/system_design.md · domain/capabilities.md
feeds-into: execution/tasks.md (Scope boundary) · execution/dependency_graph.md · implementation/backend_guide.md · implementation/frontend_guide.md
owner: AI-generated in P4 · human-approved at Gate G2
sync-rule: If a module or path changes, regenerate the Scope boundary of every task that touches it and re-run `specs.sh check`.
updated: 2026-12-18
---

# Module map & path ownership

> AI instruction: This file is the source for task **scope boundaries**. Every source path belongs to exactly one module. A task's `INCLUDED` paths must come from the paths below. Modules may depend only on the modules listed in `May depend on`; a dependency that is not listed is a defect. In multi-agent work, this map is what makes parallel tasks safe: two tasks that own different modules cannot conflict.

---

## Modules

| Module | Responsibility | Owned paths | May depend on | Exposes |
|---|---|---|---|---|
| `noisex-dsp` | Pure-Rust 48 kHz voice DSP primitives: 80 Hz biquad HPF, `DenoiserStage` trait, `Eco` (`nnnoiseless`) & `Max` (`DeepFilterNet3` `tract-onnx` + `realfft`) engines, `CR-003` delay-aligned wet/dry mixer, VAD Noise Gate, Soft Limiter, denormal/`NaN` guard (`DR-007`), `CR-001`/`CR-002` level math | `crates/noisex-dsp/**` | *(none — zero internal dependencies, zero OS/UI crates)* | `DspChain`, `DenoiserProfile`, `DspParamsSnapshot`, `DenoiserStage`, `AudioMetrics` |
| `noisex-audio` | Windows audio I/O & real-time transport: `AudioBackend` trait, `Wasapi` & feature-gated `Asio` (`cpal`) device enumeration/streams, Virtual Audio Cable heuristic badging, `rtrb` SPSC ring buffers, `rubato` `AdaptiveResampler` + `CR-004` PI drift controller, `windows-rs` MMCSS `"Pro Audio"` thread guard | `crates/noisex-audio/**` | `noisex-dsp` | `AudioBackend`, `CpalAudioBackend`, `MockAudioBackend`, `AudioEndpointInfo`, `AudioHostKind`, `AdaptiveResampler`, `MmcssGuard`, `SpscAudioRing` |
| `noisex-core` | Application orchestration & domain invariants: `EngineController`, dual `AudioPipeline` lifecycle (`WF-001`), `MicMonitorController` (`WF-002`, `DR-004`), `RoutingValidator` (`Feedback Loop Guard` `DR-001`..`DR-003`), hot-plug reconnect supervisor (`DR-009`), lock-free `EngineTelemetry`, atomic `ConfigStore` (`%APPDATA%\noiseX\config.toml`, `WF-004`) | `crates/noisex-core/**` | `noisex-dsp`, `noisex-audio` | `EngineController`, `EngineCommand`, `EngineEvent`, `EngineError`, `AppConfig`, `RoutingValidator`, `EngineTelemetrySnapshot` |
| `noisex-app` | Desktop GUI & Windows System Tray binary (`noiseX.exe`): `eframe`/`egui` compact main view & collapsible Advanced Drawer, 60 FPS ballistic dB meters, `tray-icon` System Tray Controller (0% hidden GPU `NFR-005`), `Local\` single-instance Win32 guard (`DR-008`), design tokens | `crates/noisex-app/**`, `assets/**` | `noisex-core`, `noisex-audio`, `noisex-dsp` | Binary `noisex-app` (`noiseX.exe`) |
| `noisex-cli` | Offline verification, WAV processing & benchmark CLI binary (`noisex-cli.exe`): `devices`, `process` (`hound` streaming WAV reader/writer), and `bench` (RTF & `CR-005` latency verifier) | `crates/noisex-cli/**`, `tests/fixtures/**` | `noisex-core`, `noisex-audio`, `noisex-dsp` | Binary `noisex-cli` (`noisex-cli.exe`) |
| `workspace-infra` | Root Cargo workspace manifest, lint/license policies, demo scripts & docs (`Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.gitignore`, `.github/workflows/**`, `scripts/**`, `README.md`, `AGENTS.md`, `THIRD_PARTY_NOTICES.md`) | `Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.gitignore`, `.github/**`, `scripts/**`, `README.md`, `AGENTS.md`, `THIRD_PARTY_NOTICES.md` | — | Workspace build, CI quality gates, slice demo runners |

## Shared and restricted paths

Paths that no ordinary feature task may edit casually. Changes go through a dedicated infrastructure task or `state/change_requests.md`.

| Path | Why restricted | Who may change it |
|---|---|---|
| `.specs/contracts/**` | Frozen interface & schema contracts after P4/G3 | Architect via `state/change_requests.md` |
| `Cargo.toml` (root), `Cargo.lock`, `deny.toml`, `clippy.toml`, `.github/**` | Workspace-wide dependencies and CI gates affect every crate | Tasks explicitly declaring `workspace-infra` in `INCLUDED` (`Required capabilities: infrastructure`) |
| `crates/noisex-audio/src/mmcss.rs` | Sole audited Win32 `unsafe` FFI boundary (`T-005`) | Tasks explicitly scoped to `crates/noisex-audio/**` with FFI review |

## Dependency rules

1. **Strict Acyclic Crate DAG:** Dependencies point strictly inward along `noisex-app` / `noisex-cli` → `noisex-core` → `noisex-audio` → `noisex-dsp`. Reverse or lateral imports (`noisex-app` ↔ `noisex-cli`, `noisex-dsp` → anything) are forbidden and rejected by Cargo's crate graph.
2. **Pure DSP Isolation:** `noisex-dsp` must have **zero** OS, audio-driver, filesystem, networking, or GUI crate dependencies (`cpal`, `windows`, `eframe`, `tray-icon`, `toml` are forbidden inside `crates/noisex-dsp/Cargo.toml`).
3. **Unsafe Code Quarantine:** `#![forbid(unsafe_code)]` must be declared at the root `src/lib.rs` / `src/main.rs` of `noisex-dsp`, `noisex-core`, `noisex-app`, and `noisex-cli`. Only `noisex-audio` may contain minimal `unsafe` blocks for `windows-rs` MMCSS calls (`#![deny(unsafe_op_in_unsafe_fn)]`).
4. **Public Contract Boundaries Only:** Crates communicate exclusively through `pub` types exported in `lib.rs` matching `contracts/api_contracts.md` and `architecture/data_model.md`.
5. **Zero Network Crates Workspace-Wide:** No crate in the workspace may depend on HTTP, WebSocket, or raw socket libraries (`reqwest`, `hyper`, `ureq`, `tungstenite`, `tokio`) per `DR-006` and `NFR-007`.

## Architecture fitness functions

| Rule | Check | Where it runs |
|---|---|---|
| Acyclic crate graph & zero forbidden dependencies in `noisex-dsp` | `cargo tree -p noisex-dsp` assertion + `cargo deny check bans` | CI & task verification |
| Zero network / socket usage (`DR-006`, `NFR-007`) | `clippy.toml` disallowed `std::net` types + `cargo deny check bans` | CI (`cargo clippy --workspace --all-targets -- -D warnings`) |
| `#![forbid(unsafe_code)]` outside `noisex-audio` (`T-005`) | Rust compiler attribute check across workspace crates | Every `cargo check` / `cargo test` |
| Zero heap allocations on DSP & resampler real-time frame loop (`DR-005`, `NFR-006`) | `cargo test -p noisex-dsp --test realtime_no_alloc` (`assert_no_alloc` harness) | CI & DSP task verification |
| RTF & latency performance budgets (`NFR-001`, `NFR-004`) | `cargo run --release -p noisex-cli -- bench --assert-budgets` | CI release job & pre-release gate |
| No file path owned by two overlapping unordered tasks | `bash .specs/tools/specs.sh check --strict` | CI & every phase gate |
| Permissive licenses & zero RustSec advisories (`NFR-011`) | `cargo deny check licenses advisories` | CI |

## Reuse

Shared internal components listed here must be reused rather than duplicated across crates:

| Name | Path | Purpose |
|---|---|---|
| `AudioMetrics` & `CR-002` dBFS helpers | `crates/noisex-dsp/src/metrics.rs` | Shared RMS/peak/attenuation dBFS calculation used by DSP worker telemetry, `egui` meters, and `noisex-cli` |
| `MockAudioBackend` | `crates/noisex-audio/src/mock.rs` | Deterministic in-memory audio device & drift simulator reused across `noisex-audio`, `noisex-core`, and UI integration tests |
| `RoutingValidator` | `crates/noisex-core/src/routing.rs` | Single source of truth for `DR-001`..`DR-003` loop and multi-ASIO validation (never re-implement device loop checks inside `noisex-app` widgets) |
| `ConfigStore` | `crates/noisex-core/src/config.rs` | Atomic TOML load/clamp/backup/save reused by both `noisex-app` and `noisex-cli` |
