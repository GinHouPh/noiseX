---
role: architecture-decision-records
format: append-only — never edit past entries
read: scan at session start · read fully before making architectural decisions
owner: AI appends · human reviews
updated: 2026-12-18
---

# Architecture Decisions Log (ADR)

> AI instruction: Before making any architectural decision, scan this log. If a relevant past decision exists, follow it — do not relitigate it. Append new decisions immediately with attribution, options considered, consequences, reversibility, and revisit trigger. Never edit or delete past entries.

---

## ADR-001: Gate G1 Scope Baseline — Windows Pure-Rust Bidirectional Voice-Call Noise Cancellation Engine
**Date:** 2026-12-18
**Status:** accepted
**Decided by:** Human Project Owner
**Proposed in:** Gate G1 (`P2` scope review)
**Reviewers:** Layer-2 Plan Critic (Cycle 2 `approved`), Human Project Owner

**Context:** Desktop voice callers need low-latency outbound (TX) and inbound (RX) noise suppression on Windows without GPU vendor lock-in, cloud accounts, or custom kernel driver signing costs.

**Options considered:**
- A. Approve MVP scope (`CAP-001`..`CAP-006`, `US-001`..`US-010`) pairing with user-installed Virtual Audio Cables, dual neural profiles (`Eco` + `Max`), switchable RX `MonoCentered`/`DualStereo`, `Mic Monitor`, tray GUI, and `noisex-cli`, deferring global hotkeys and registry auto-start to `R2`.
- B. Pull global hotkeys and Windows startup registry auto-launch into MVP.
- C. Build a custom Windows kernel WaveRT virtual audio driver in MVP.

**Decision:** Option A — delivers complete end-to-end bidirectional call denoising and self-test verification in Pure Rust with `$0` external cost and zero kernel-signing blockers.

**Consequences:** Keeps MVP focused on deterministic real-time audio quality and safe virtual-cable routing; requires clear UI guidance and `Feedback Loop Guard` (`DR-001`, `DR-002`) when users install VB-Cable.

**Reversibility:** reversible (via `state/change_requests.md`)
**Requirements/NFRs driving it:** `OBJ-001`..`OBJ-005`, `CAP-001`..`CAP-006`
**Affects:** `foundation/brief.md` · `domain/capabilities.md` · `domain/user_stories.md`
**Revisit if:** Owner requests `R2` ergonomics after Milestone 1 demo.

---

## ADR-002: Five-Crate Modular Monolith Cargo Workspace with Wait-Free Real-Time Thread Separation
**Date:** 2026-12-18
**Status:** accepted (subject to Gate G2 confirmation)
**Decided by:** Architect (`P4`)
**Proposed in:** `P4` Architecture Design
**Reviewers:** Human Project Owner (Gate G2)

**Context:** Real-time desktop audio requires strict separation between wait-free DSP/callback execution (`2.5–10 ms` deadlines) and non-real-time OS/UI/filesystem work (`egui` rendering, TOML persistence, device enumeration), while enabling parallel multi-agent tasks with non-overlapping file paths.

**Options considered:**
- A. Single flat Cargo binary crate — fast initial setup, but allows accidental cross-imports of blocking locks, filesystem I/O, or UI types into real-time DSP code and causes merge conflicts across parallel tasks.
- B. Five-crate Cargo workspace (`crates/noisex-dsp`, `crates/noisex-audio`, `crates/noisex-core`, `crates/noisex-app`, `crates/noisex-cli`) compiled into one desktop `.exe` and one CLI `.exe`, bridged at runtime by `rtrb` SPSC ring buffers and atomics.
- C. Daemon + IPC Client split (background Windows service + separate GUI process over named pipes) — isolates UI crashes, but complicates per-user WASAPI/ASIO session visibility, MMCSS permissions, and 60 FPS dB meter streaming.

**Decision:** Option B — a modular monolith Cargo workspace enforces `#![forbid(unsafe_code)]` and zero-OS purity in `noisex-dsp` at compile time while shipping a single lightweight portable desktop executable.

**Consequences:** Parallel agents can build `noisex-dsp`, `noisex-audio`, `noisex-cli`, and `noisex-app` concurrently once contracts freeze; `noisex-dsp` can be benchmarked and fuzz-tested completely headlessly.

**Reversibility:** costly-to-reverse (changing crate boundaries later rewrites every task scope and import path)
**Requirements/NFRs driving it:** `DR-005`, `NFR-001`, `NFR-005`, `NFR-006`, `NFR-012`
**Affects:** `architecture/system_design.md` · `architecture/module_map.md` · `implementation/backend_guide.md`
**Revisit if:** Enterprise deployment later requires a headless Windows Service decoupled from interactive desktop sessions.

---

## ADR-003: Dual Embedded Pure-Rust Neural Denoisers (`nnnoiseless` + `tract-onnx` `DeepFilterNet3`) Behind `DenoiserStage` Trait
**Date:** 2026-12-18
**Status:** accepted (subject to Gate G2 confirmation & `SPK-001`)
**Decided by:** Architect (`P4`)
**Proposed in:** `P4` Architecture Design
**Reviewers:** Human Project Owner (Gate G2)

**Context:** Users require both an ultra-lightweight low-latency profile (`Eco`) and a heavy transient-suppression profile (`Max`) in 100% Pure Rust, yet discovery (`P1`) revealed `deep_filter 0.2.5` on crates.io has been unmaintained since July 2022.

**Options considered:**
- A. Depend on crates.io `deep_filter 0.2.5` directly — pulls legacy 2022 `tract`/`ndarray` dependencies that conflict with modern Rust workspace crates.
- B. Link C++ `onnxruntime.dll` via `ort` crate — violates the Pure-Rust mandate and adds ~60+ MB of native DLLs.
- C. Define a zero-allocation `DenoiserStage` trait (`480`-sample = `10 ms` hop @ `48 kHz`) backed by `nnnoiseless 0.5.2` for `Eco` and an internal pure-Rust `dfnet3` implementation on `tract-onnx 0.23.11` + `realfft 3.5.1` with embedded `include_bytes!` ONNX sub-models (`enc.onnx`, `erb_dec.onnx`, `df_dec.onnx`) for `Max`.

**Decision:** Option C — stays 100% Pure Rust on actively maintained 2026 crates, pre-allocates all state buffers at startup (`DR-005`), embeds immutable verified weights (`T-004`), and unifies both models behind one `10 ms` frame hop interface.

**Consequences:** Eliminates external `.onnx` file loading errors and C++ DLL bloat; requires verifying `dfnet3` STFT/ERB parity and single-channel `RTF ≤ 0.20` in `SPK-001`.

**Reversibility:** costly-to-reverse
**Requirements/NFRs driving it:** `US-001`, `NFR-001`, `NFR-003`, `NFR-004`, `NFR-006`, `T-004`
**Affects:** `architecture/system_design.md` · `crates/noisex-dsp` · `execution/spikes.md`
**Revisit if:** `SPK-001` measures `tract-onnx 0.23` single-channel RTF `> 0.20`, in which case we fall back to quantized/pruned DFNet3-ll (low-latency) weights on the same `tract-onnx` engine.

---

## ADR-004: Per-Endpoint `WASAPI` / Feature-Gated `ASIO` Streams Bridged by `rtrb`, PI-Controlled `rubato` Resampler, and MMCSS `"Pro Audio"`
**Date:** 2026-12-18
**Status:** accepted (subject to Gate G2 confirmation & `SPK-002`/`SPK-003`)
**Decided by:** Architect (`P4`)
**Proposed in:** `P4` Architecture Design
**Reviewers:** Human Project Owner (Gate G2)

**Context:** Physical microphones, headphones, ASIO interfaces, and Virtual Audio Cables run on unsynchronized sample clocks and different host APIs (Zoom/Teams/Discord only speak WASAPI, while pro XLR mics often use ASIO).

**Options considered:**
- A. Synchronous single-callback duplex stream — fails whenever input and output belong to different devices, different sample rates, or different host backends (e.g., ASIO input → WASAPI VB-Cable output), and drifts into XRuns within minutes.
- B. Per-endpoint `cpal 0.18.2` capture/render streams (`Wasapi` default, `Asio` behind `--features asio`) feeding lock-free `rtrb 0.4.1` SPSC ring buffers into a dedicated `windows-rs` MMCSS `"Pro Audio"` DSP worker running `rubato 5.1.1` with a PI drift-ratio controller (`CR-004`).
- C. Global Windows Equalizer APO DLL injection — outbound-only, fragile across Windows updates, and cannot cleanly isolate inbound call audio from system music.

**Decision:** Option B — cleanly bridges any capture endpoint (WASAPI or ASIO) to any non-looping render endpoint (WASAPI Virtual Audio Cable or headphones) with deterministic clock-drift compensation and scheduler priority protection.

**Consequences:** Prevents clock-drift crackling on multi-hour calls and enables hybrid ASIO-to-VB-Cable workflows (`R-004`); adds ~`5–10 ms` target midpoint ring cushion accounted for in `CR-005` (`NFR-001`).

**Reversibility:** costly-to-reverse
**Requirements/NFRs driving it:** `US-003`, `US-005`, `DR-003`, `DR-005`, `CR-004`, `NFR-001`, `NFR-002`
**Affects:** `architecture/system_design.md` · `crates/noisex-audio` · `execution/spikes.md`
**Revisit if:** `SPK-002` shows `cpal` shared WASAPI cannot request `< 10 ms` periods on Windows 11, triggering direct `IAudioClient3::InitializeSharedAudioStream` via `windows-rs` inside `noisex-audio`.

---

## ADR-005: Pure-Rust `eframe`/`egui` + `tray-icon` UI and Atomic Local `config.toml` Persistence
**Date:** 2026-12-18
**Status:** accepted (subject to Gate G2 confirmation)
**Decided by:** Architect (`P4`)
**Proposed in:** `P4` Architecture Design
**Reviewers:** Human Project Owner (Gate G2)

**Context:** `noiseX` stays resident throughout the workday during voice calls; its GUI and configuration layer must consume `< 80 MB RAM` total and `0%` GPU when closed to the Windows system tray.

**Options considered:**
- A. Tauri (`WebView2`) + SQLite — adds ~100–150 MB WebView2 multi-process RAM overhead and unnecessary relational SQL migrations for ~20 scalar settings.
- B. `eframe 0.38.1` (`egui`) + `tray-icon 0.28.0` + atomic `%APPDATA%\noiseX\config.toml` (`serde` + `toml`).
- C. `iced` + JSON file — clean Elm architecture, but higher boilerplate for 60 FPS smoothed dB audio meters and dynamic viewport hide/restore on Win32 tray events.

**Decision:** Option B — pure-Rust single binary (`< 25 MB`), effortless 60 FPS atomic level meters when visible, `ViewportCommand::Visible(false)` for `0` repaints/sec in tray mode (`NFR-005`), and human-readable atomic TOML configuration (`NFR-009`).

**Consequences:** Eliminates all SQL database and browser engine dependencies; requires explicit theme tokens (`contracts/design_system.md`) so immediate-mode `egui` stays crisp and accessible (`NFR-010`).

**Reversibility:** reversible (UI consumes `noisex-core` strictly via `EngineController` API contract)
**Requirements/NFRs driving it:** `US-008`, `US-009`, `NFR-005`, `NFR-009`, `NFR-010`
**Affects:** `contracts/database_schema.md` · `contracts/ui_contracts.md` · `contracts/design_system.md` · `implementation/frontend_guide.md`
**Revisit if:** Product expands beyond a single-window control panel into complex multi-window visual node-graph routing.

---

## ADR-006: Gate G2 Architecture & Frozen Contracts Approval (with MSRV 1.87+ & DFNet3 Low-Latency Refinement)
**Date:** 2026-12-18
**Status:** accepted
**Decided by:** Human Project Owner
**Proposed in:** Gate G2 (`P4` architecture review) + `P5` upstream manifest verification
**Reviewers:** Layer-2 Architecture Critic (Cycle 2 `approved`), Human Project Owner

**Context:** Human Project Owner reviewed and approved Gate G2 (`ADR-002`..`ADR-005`). Upstream crate manifest audit in `P5` confirmed `rubato 5.1.1` requires MSRV `1.87+` and `DeepFilterNet` provides a dedicated low-latency voice model (`DeepFilterNet3_ll_onnx.tar.gz`) with minimal lookahead.

**Options considered:**
- A. Approve `ADR-002`..`ADR-005`, bump MSRV to `1.87+`, and target `DeepFilterNet3_ll_onnx` low-latency weights for `Max` profile (`SPK-001`).
- B. Pin older `rubato 0.16` to retain MSRV `1.85`.

**Decision:** Option A — modern `rubato 5.1.1` (`audioadapter 5.0`) + Rust `1.87+` and `DeepFilterNet3_ll_onnx` maximize real-time drift accuracy and latency margin under `35.0 ms` (`NFR-001`).

**Consequences:** Clean greenfield build on current stable Rust `1.87+`; `A-005` (`--features asio` boundary) confirmed.

**Reversibility:** costly-to-reverse (architecture baseline frozen for Build mode)
**Requirements/NFRs driving it:** `NFR-001`..`NFR-012`
**Affects:** `architecture/system_design.md` · `implementation/coding_standards.md` · `implementation/infrastructure.md` · `execution/spikes.md`
**Revisit if:** `SPK-001` or `SPK-002` runtime benchmarks breach `NFR-001` or `NFR-004` budgets during Build bootstrap.

---

## ADR-007: Gate G3 Baseline Approval (`baseline/v1`) and Transition to Build Mode
**Date:** 2026-12-18
**Status:** accepted
**Decided by:** Human Project Owner
**Proposed in:** Gate G3 (`P7` baseline review)
**Reviewers:** Layer-2 P7 Whole-Plan Critic (Cycle 2 `approved`, strict Builder Dry Run `PASS`), Human Project Owner

**Context:** All Tiers 0–5 and Operations specifications passed `specs.sh check --strict` (`0` failures, `0` warnings) and independent P7 whole-plan critic & dry-run verification.

**Options considered:**
- A. Approve and tag `baseline/v1`, freeze Tier 3 contracts and Tier 5 task definitions (`TASK-001`..`TASK-020`), and set `Phase: building` starting at Milestone `M0` (`S-000` Walking Skeleton).
- B. Hold in Plan mode for scope/schedule revisions.

**Decision:** Option A — freeze `baseline/v1` and transition project state to `building` (`Active milestone: M0`).

**Consequences:** Any subsequent scope, contract, or task-definition modification must follow `.specs/state/change_requests.md` and bump to `baseline/v2`. Runtime spikes `SPK-001`..`SPK-003` execute as gated benchmarks once Rust `1.87+` (`rustup`) is installed on the host.

**Reversibility:** reversible via `state/change_requests.md` (`baseline/v2`)
**Requirements/NFRs driving it:** `OBJ-001`..`OBJ-005`, `NFR-001`..`NFR-012`
**Affects:** `state/current_state.md` · `foundation/brief.md` · git tag `baseline/v1`
**Revisit if:** Runtime spike results (`SPK-001` / `SPK-002`) require an ADR adjustment.

---

## ADR-008: Adopt Zero-Allocation Pure-Rust Hybrid Neural + STFT Deep-Filter Engine for `Max` Profile (Superseding `tract-onnx` Runtime in `ADR-003` / `ADR-006`)
**Date:** 2026-12-22
**Status:** accepted (supersedes `tract-onnx` runtime aspect of `ADR-003` and `ADR-006`)
**Decided by:** Human Project Owner
**Proposed in:** `SPK-001` runtime spike evaluation (`CR-002`)
**Reviewers:** Human Project Owner, Builder/Architect `gm-20261218-132000`

**Context:** Runtime execution of `SPK-001` under `CountingAlloc` in `--release` (`lto = "thin"`, `x86-64-v3`) proved that `tract-onnx 0.23.11`'s `State::run` allocates `316–321` heap tensors (`40–61 MB/s`) per `10 ms` audio frame (violating hard invariant `DR-005` and `NFR-006`), while `DeepFilterNet3_ll_onnx` weighs `39.02 MB` at `RTF = 0.6077` (violating `NFR-012` `< 25 MB` and `NFR-004` `RTF ≤ 0.20`) and `DeepFilterNet3_onnx` adds `30 ms` DSP delay (`43 ms` total > `35 ms` `NFR-001`).

**Options considered:**
- A. **Zero-Alloc Hybrid `Max` Engine (`MaxDenoiserStage` in `noisex-dsp`)**: Pre-allocated pure-Rust neural GRU voice/Bark core (`nnnoiseless::RnnModel`) cascaded into a `960`-sample (`20 ms` Vorbis window, `10 ms` hop + `10 ms` 1-frame lookahead = `33.0 ms` total pipeline latency) `realfft 3.5.1` STFT stage implementing 32-band ERB perceptual masking, `10 ms` lookahead spectral-flux transient/keyboard-clatter suppression, 96-bin 5-tap complex Wiener/harmonic deep filtering, and perceptual post-filtering.
- B. Offload `tract-onnx` `DFNet3_standard` (`8.2 MB`) onto a lock-free SPSC sidecar thread (`~43 ms` latency, `RTF ≈ 0.21`).
- C. Run `tract-onnx` inline and relax `DR-005`, `NFR-001`, and `NFR-006` for `Max`.

**Decision:** Option A — selected by Human Project Owner to uphold 100% of hard real-time invariants (`0` heap allocations per frame, `≤ 35.0 ms` total latency, `RTF ≤ 0.05` << `0.20`, and `< 10 MB` single `.exe`) while providing dedicated `10 ms`-lookahead transient/keyboard suppression and multi-tap complex harmonic deep filtering in `Max`.

**Consequences:** Removes `tract-onnx` and `tract-pulse` from runtime dependencies (cutting clean `--release` compile times from ~28 minutes to ~20 seconds and binary size by ~12 MB); preserves 100% of Tier 3 API, TOML, CLI, and UI contracts (`DenoiserProfile::Max` unchanged).

**Reversibility:** reversible (behind `DenoiserStage` trait in `crates/noisex-dsp`)
**Requirements/NFRs driving it:** `DR-005`, `NFR-001`, `NFR-003`, `NFR-004`, `NFR-006`, `NFR-012`, `US-001`
**Affects:** `crates/noisex-dsp` · `Cargo.toml` · `execution/spikes.md` · `execution/tasks.md` (`TASK-007`) · `implementation/infrastructure.md`
**Revisit if:** A zero-allocation pre-planned arena neural compiler crate matures in Pure Rust for larger custom models in R2+.

---

## ADR-009: Gate G4 Release Approval (`v1.0.0`) — Milestone M1 Shipment
**Date:** 2026-12-22
**Status:** accepted
**Decided by:** Human Project Owner
**Proposed in:** Gate G4 (`release_plan.md` §6 scorecard review)
**Reviewers:** Human Project Owner, Builder/Verifier `gm-20261218-132000`

**Context:** All 20 tasks (`TASK-001`..`TASK-020`) finished and integrated on `main`; `demo_s003.ps1` passed the full MVP scorecard (`OBJ-001` Eco 23 ms / Max 33 ms; `OBJ-002` ±150 ppm soaks 0 XRuns; `OBJ-003` Eco 26.7 dB / Max 36.7 dB; `OBJ-004` RTF 0.019/0.020, `noiseX.exe` 13.8 MB; `OBJ-005` loop guards + 1-click Test Mic). This host has no VB-Cable installed (0 virtual cables), so live-call UAT (`release_plan.md` §2, UAT-01..05) was not performed; routing/streaming behavior is proven by `MockAudioBackend` FLOW-001..FLOW-005 E2E suites.

**Options considered:**
- A. Approve Gate G4, tag `v1.0.0`, and waive live VB-Cable UAT as owner-accepted risk (defer live-call UAT to post-release dogfooding).
- B. Hold release until live VB-Cable UAT is performed on a suitably equipped host.

**Decision:** Option A — Human Project Owner approved Gate G4 and directed tagging `v1.0.0` on 2026-12-22.

**Consequences:** `v1.0.0` ships with automated evidence for all Must stories/NFRs; live VB-Cable UAT (UAT-01..05) remains an open post-release verification item tracked in `release_plan.md` §2 (marked waived at G4, not performed). Milestone M2 (`R2 v1.1`: global hotkeys, auto-launch/signed installer) is scheduled after `v1.0.0`.

**Reversibility:** reversible via a follow-up release (`v1.0.1`) or `state/change_requests.md`
**Requirements/NFRs driving it:** `OBJ-001`..`OBJ-005`, `NFR-001`..`NFR-012`, `US-001`..`US-010`
**Affects:** `operations/release_plan.md` · `operations/handoff.md` · `state/current_state.md` · git tag `v1.0.0`
**Revisit if:** Post-release live VB-Cable UAT reveals a routing/audio defect, or M2 planning (`S-004`/`S-005`) begins.
