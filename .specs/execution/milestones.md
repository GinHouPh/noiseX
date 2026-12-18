---
tier: 5
role: milestones-and-vertical-slices
depends-on: domain/capabilities.md · foundation/risks.md · execution/spikes.md
feeds-into: execution/tasks.md · execution/dependency_graph.md · execution/sprint_plan.md · operations/release_plan.md
owner: AI-generated in P6 (planner) · human-approved at Gate G3
sync-rule: If a slice or exit criterion changes, regenerate the affected tasks and dependency graph.
updated: 2026-12-18
---

# Milestones & vertical slices

> AI instruction: The planning hierarchy is **Project → Milestone → Slice → Task**. Every slice is a user-visible capability cut across configuration/data, core engine, CLI/UI, and automated tests, ending with an **integration task** and a **demo task**. Rolling-wave detail: **M0** and **M1** (complete MVP `v1.0`) are fully tasked (`TASK-001`..`TASK-020`); **M2** (`R2 v1.1` polish) stays at slice level until M1 exit review.

---

## Milestone overview

| Milestone | Goal | Exit criteria | Detail level | Target range (active effort / elapsed, confidence) | Status |
|---|---|---|---|---|---|
| **M0 — Walking Skeleton** | Reproducible 5-crate Rust `1.87+` workspace, git repo, CI gates, logging, and thinnest vertical path (`UI/CLI` → `EngineController` → `MockAudioBackend` & `config.toml` → back) | All `infrastructure.md` lint/test commands pass from clean checkout; CI workflow committed; `e2e_s000_smoke` and `demo_s000.ps1` pass | Full tasks (`TASK-001`..`TASK-005`) | `7–11h` active · `1–2 days` elapsed (`85%` confidence) | planned |
| **M1 — MVP Voice Call Engine (`v1.0`)** | Complete Windows real-time voice-call noise cancellation engine (`Eco` + `Max` DSP, `noisex-cli`, WASAPI/ASIO + PI drift resampler, 3-way TX/RX routing + Loop Guard + hot-plug, `"Test Mic"`, compact `egui` window & 0%-GPU system tray) | All 10 Must stories (`US-001`..`US-010`), 9 Domain Rules (`DR-001`..`DR-009`), and 12 Must NFRs (`NFR-001`..`NFR-012`) verified; `demo_s001`..`demo_s003` pass on `main` | Full tasks (`TASK-006`..`TASK-020`) | `36–54h` active · `1.5–2.5 weeks` elapsed with parallel lanes (`75%` confidence) | planned |
| **M2 — Desktop Ergonomics & Installer (`R2 v1.1`)** | Rebindable global hotkeys (`CAP-007`), Windows startup auto-launch (`CAP-008`), and signed MSI/Winget installer | Hotkeys work without Discord/Teams collisions; `--minimized` login launch verified | Slice level (`S-004`, `S-005`) | `10–16h` active · `3–5 days` elapsed (`70%` confidence) | planned |

---

## M0 — Walking skeleton (required)

Proves the 5-crate Pure-Rust architecture and toolchain before feature volume work:
1. Git repository initialized + Rust `1.87+` workspace (`noisex-dsp`, `noisex-audio`, `noisex-core`, `noisex-app`, `noisex-cli`), `#![forbid(unsafe_code)]` boundaries, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `AGENTS.md`, `THIRD_PARTY_NOTICES.md`.
2. GitHub Actions CI (`.github/workflows/ci.yml`) running all 7 `implementation/infrastructure.md` gates on `windows-latest`.
3. Non-blocking rolling `tracing` file logger + `noisex-cli devices` health check.
4. One vertical round-trip: `noisex-app` / `noisex-cli` loads `AppConfig` from `config.toml` → queries `EngineController` + `MockAudioBackend` → toggles stub state & saves `config.toml`, verified by `e2e_s000_smoke.rs` and `scripts/demos/demo_s000.ps1`.

---

## Slices

### S-000: Walking skeleton vertical round-trip across UI/CLI, `EngineController`, `MockAudioBackend`, and `config.toml` with CI green
Milestone: `M0`      Capability: Foundation (`CAP-005`, `CAP-006` skeleton)      Stories: Foundation
Acceptance tests: `crates/noisex-core/tests/e2e_s000_smoke.rs`
Demo: `pwsh scripts/demos/demo_s000.ps1` — runs `specs.sh check --strict`, `cargo clippy`, `cargo test`, and executes `noisex-cli devices --json` against default config
Depends on slices: —
Tasks: `TASK-001`, `TASK-002`, `TASK-003`, `TASK-004` (integration), `TASK-005` (demo)
Risk level: low      Spikes: —

---

### S-001: Hybrid 48 kHz Voice DSP Chain (`Eco` & `Max`) and deterministic `noisex-cli` WAV denoiser & RTF/latency benchmark
Milestone: `M1`      Capability: `CAP-001`, `CAP-006`      Stories: `US-001`, `US-002`, `US-010`
Acceptance tests: `crates/noisex-dsp/tests/realtime_no_alloc.rs`, `crates/noisex-dsp/tests/snr_quality.rs`, `crates/noisex-dsp/tests/nan_and_denormal_guard.rs`, `crates/noisex-cli/tests/e2e_flow005_cli_commands.rs`, `crates/noisex-cli/tests/bench_rtf.rs`
Demo: `pwsh scripts/demos/demo_s001.ps1` — denoises a noisy voice+keyboard WAV fixture in both `Eco` and `Max` profiles, prints `≥ 18 dB` noise floor attenuation (`NFR-003`), and passes `noisex-cli bench --profile both --assert-budgets` (`NFR-001`, `NFR-004`)
Depends on slices: `S-000`
Tasks: `TASK-006`, `TASK-007`, `TASK-008`, `TASK-009` (integration), `TASK-010` (demo)
Risk level: high      Spikes: `SPK-001`

---

### S-002: Multi-backend (`WASAPI` / `ASIO`) real-time audio transport, PI clock-drift compensation, 3-way TX/RX pipelines, `Feedback Loop Guard`, and USB hot-plug recovery
Milestone: `M1`      Capability: `CAP-002`, `CAP-003`      Stories: `US-003`, `US-004`, `US-005`, `US-006`, `US-007`
Acceptance tests: `crates/noisex-audio/tests/virtual_cable_detection.rs`, `crates/noisex-audio/tests/drift_stability.rs`, `crates/noisex-core/tests/routing_validator.rs`, `crates/noisex-core/tests/config_persistence.rs`, `crates/noisex-core/tests/hotplug_recovery.rs`, `crates/noisex-core/tests/privacy_fs_guard.rs`, `crates/noisex-core/tests/e2e_flow002_bidirectional_and_loop_guard.rs`, `crates/noisex-core/tests/e2e_flow003_asio_hybrid_and_dual_stereo.rs`
Demo: `pwsh scripts/demos/demo_s002.ps1` — enumerates live Windows WASAPI endpoints & Virtual Audio Cables, demonstrates `DR-001` single-cable bidirectional loop blocking, runs simulated `+150 ppm` dual-pipeline audio with `0` XRuns, and demonstrates `< 3 s` hot-plug recovery
Depends on slices: `S-000`, `S-001` (`noisex-audio` tasks `TASK-011`..`TASK-012` run in parallel with `S-001`!)
Tasks: `TASK-011`, `TASK-012`, `TASK-013`, `TASK-014`, `TASK-015` (integration), `TASK-016` (demo)
Risk level: high      Spikes: `SPK-002`, `SPK-003`

---

### S-003: Compact Pure-Rust `egui` control window, `≤ 2`-click `"Test Mic"` onboarding, live 60 FPS dB meters, and 0%-GPU Windows System Tray Controller
Milestone: `M1`      Capability: `CAP-004`, `CAP-005`      Stories: `US-008`, `US-009`
Acceptance tests: `crates/noisex-app/tests/theme_accessibility.rs`, `crates/noisex-app/tests/tray_idle_and_mem.rs`, `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs`, `crates/noisex-core/tests/e2e_flow004_hotplug_and_tray_lifecycle.rs`
Demo: `pwsh scripts/demos/demo_s003.ps1` — builds release `noiseX.exe` (`< 25 MB`), verifies `< 800 ms` startup, `< 80 MB` RAM, `0` hidden-tray repaints, `Mic Monitor` auto-shutoff safety (`DR-004`), and walks interactive VB-Cable call setup
Depends on slices: `S-001`, `S-002` (UI panel task `TASK-017` runs in parallel with `S-001` & `S-002` right after `S-000`!)
Tasks: `TASK-017`, `TASK-018`, `TASK-019` (integration), `TASK-020` (demo)
Risk level: medium      Spikes: —

---

### S-004 (Milestone M2 / Release R2 — Rolling-Wave Slice Level): Rebindable Global Keyboard Hotkeys
Milestone: `M2`      Capability: `CAP-007`      Stories: *(to be authored at M1 exit)*
Acceptance tests: *(defined at M2 wave planning)*
Demo: Toggle Bypass Mode and TX Mute via custom global shortcut without colliding with Discord/Teams `Ctrl+Shift+M`
Depends on slices: `S-003`
Tasks: *(rolling-wave — detailed after M1 exit review)*
Risk level: low      Spikes: —

---

### S-005 (Milestone M2 / Release R2 — Rolling-Wave Slice Level): Windows Login Auto-Launch & Signed Installer
Milestone: `M2`      Capability: `CAP-008`      Stories: *(to be authored at M1 exit)*
Acceptance tests: *(defined at M2 wave planning)*
Demo: Enable "Start with Windows (minimized to tray)" in settings, simulate login startup `--minimized`, verify last `PipelineMode` resumes silently
Depends on slices: `S-003`
Tasks: *(rolling-wave — detailed after M1 exit review)*
Risk level: low      Spikes: —

---

## Milestone exit review

At the end of **M0** and **M1**, the verifier executes all slice demo scripts (`demo_s000.ps1`..`demo_s003.ps1`) on integrated `main`, runs `noisex-cli bench --profile both --assert-budgets` and `cargo deny check`, records `state/completed/MILESTONE-Mn.md`, and logs calibration findings in `state/learning_log.md` before Gate G4 (or before detailing M2).
