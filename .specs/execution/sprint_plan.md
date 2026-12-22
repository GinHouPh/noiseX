---
tier: 5
role: current-time-box-scope
depends-on: execution/milestones.md · execution/tasks.md · execution/dependency_graph.md
feeds-into: state/current_state.md
owner: human-curated · AI-drafted
updated: 2026-12-18
---

# Sprint plan (time-box allocation)

> AI instruction: The authoritative execution order is `execution/milestones.md` and `execution/dependency_graph.md`. This file groups the 20 baseline tasks into two sequential Build time-boxes (**Sprint 1: M0 Walking Skeleton**, followed immediately by **Sprint 2: M1 MVP Voice Call Engine**). Live task status is derived via `bash .specs/tools/specs.sh status`.

---

## Current time-box (starts upon Gate G3 approval)

**Name:** Sprint 1 — Milestone M0 (`S-000` Walking Skeleton)
**Duration range:** `1–2 days` elapsed (`7–11h` active effort, `85%` confidence)
**Goal:** Git repo initialized, Rust `1.87+` 5-crate Cargo workspace compiling with `#![forbid(unsafe_code)]`, GitHub Actions 7-gate CI green, and end-to-end skeleton round-trip (`AppConfig` ↔ `EngineController` + `MockAudioBackend` ↔ CLI/app) verified by `demo_s000.ps1`.
**Capacity:** 1–2 parallel AI agent worktrees + Project Owner Windows toolchain bootstrap (`rustup`).

### Sprint 1 — In scope (`M0`)

| Task ID | Title | Slice | Lane | Estimate (active) | Priority |
|---|---|---|---|:--:|:-:|
| `TASK-001` | Bootstrap 5-crate Rust 1.87+ workspace, pinned `Cargo.lock`, lint/license policies & `AGENTS.md` | `S-000` | `workspace-infra` | `1.5–3h` | P0 |
| `TASK-002` | Add GitHub Actions Windows CI workflow enforcing all 7 quality & budget gates | `S-000` | `workspace-infra` | `1–1.5h` | P0 |
| `TASK-003` | Implement skeleton vertical path (`AppConfig` ↔ `EngineController` + `MockAudioBackend` ↔ CLI/app) | `S-000` | `core-skeleton` | `3–5h` | P0 |
| `TASK-004` | Integrate Slice `S-000` walking-skeleton E2E smoke test | `S-000` | `noisex-core` | `0.5–1.5h` | P0 |
| `TASK-005` | Create & run Slice `S-000` walking-skeleton reproducible demo script | `S-000` | `workspace-infra` | `0.5–1h` | P0 |

---

## Next time-box (queued immediately after `TASK-005` / M0 exit)

**Name:** Sprint 2 — Milestone M1 (`S-001`..`S-003` Complete MVP `v1.0`)
**Duration range:** `1.5–2.5 weeks` elapsed with 2–3 parallel lanes (`36–54h` active effort, `75%` confidence)
**Goal:** Deliver hybrid 48 kHz voice DSP (`Eco` + `Max` `DeepFilterNet3_ll`), `noisex-cli`, multi-backend (`WASAPI` + `ASIO`) PI clock-drift transport, 3-way TX/RX pipelines with `Feedback Loop Guard` & USB hot-plug recovery, `"Test Mic"` onboarding, and compact `egui` + 0%-GPU Windows system tray app.
**Capacity:** Up to 3 parallel AI agent worktrees (`noisex-dsp`, `noisex-audio`, `noisex-app` lanes) + human live VB-Cable UAT.

### Sprint 2 — In scope (`M1`)

| Task ID | Title | Slice | Lane | Estimate (active) | Priority |
|---|---|---|---|:--:|:-:|
| `TASK-006` | Classical 48 kHz filters, `CR-001`/`CR-002` metrics, `DR-007` sanitizer & `Eco` (`nnnoiseless`) | `S-001` | `noisex-dsp` | `3–5h` | P0 |
| `TASK-007` | `Max` (`DeepFilterNet3_ll` on `tract-onnx 0.23`), `CR-003` `DspChain`, Bypass & zero-alloc proof | `S-001` | `noisex-dsp` | `4–7h` | P0 |
| `TASK-008` | `noisex-cli` (`devices`, streaming `process`, `bench --assert-budgets`) & WAV fixtures | `S-001` | `noisex-cli` | `3–5h` | P0 |
| `TASK-009` | Slice `S-001` CLI contract, SNR quality & RTF budget E2E test suite (`FLOW-005`) | `S-001` | `noisex-cli` | `1.5–2.5h` | P0 |
| `TASK-010` | Slice `S-001` WAV denoising & RTF benchmark demo script (`demo_s001.ps1`) | `S-001` | `workspace-infra` | `0.5–1h` | P0 |
| `TASK-011` | `CpalAudioBackend` (`Wasapi` + `Asio`), Virtual Cable detector, `MmcssGuard` & `MockAudioBackend` | `S-002` | `noisex-audio` | `3.5–6h` | P0 |
| `TASK-012` | Wait-free `SpscAudioRing` (`rtrb`) & `AdaptiveResampler` (`rubato 5.1` + `CR-004` PI drift) | `S-002` | `noisex-audio` | `3.5–6h` | P0 |
| `TASK-013` | `RoutingValidator` (`DR-001`..`DR-003`), atomic `ConfigStore` & 3-way `AudioPipeline` (`TX`/`RX`) | `S-002` | `noisex-core` | `4–6h` | P0 |
| `TASK-014` | `MicMonitorController` (`DR-004`), hot-plug `2 s` supervisor (`DR-009`) & privacy guard (`DR-006`) | `S-002` | `noisex-core` | `3–5h` | P0 |
| `TASK-015` | Slice `S-002` E2E bidirectional routing, ASIO hybrid & stereo panning suite (`FLOW-002`, `FLOW-003`) | `S-002` | `noisex-core` | `2–3.5h` | P0 |
| `TASK-016` | Slice `S-002` multi-backend routing & clock-drift demo script (`demo_s002.ps1`) | `S-002` | `workspace-infra` | `0.5–1h` | P0 |
| `TASK-017` | Studio Dark `DesignTokens`, WCAG test, `strings.rs` & all 6 `egui` control panels | `S-003` | `noisex-app` | `3.5–6h` | P0 |
| `TASK-018` | `SystemTrayMenu`, 0%-GPU hidden tray (`NFR-005`), `DR-008` single-instance & `MainCompactWindow` | `S-003` | `noisex-app` | `3.5–6h` | P0 |
| `TASK-019` | Slice `S-003` onboarding/monitor & tray E2E tests (`FLOW-001`, `FLOW-004`) | `S-003` | `noisex-core` | `1.5–3h` | P0 |
| `TASK-020` | Author `README.md` VB-Cable quickstart & run Slice `S-003` full MVP demo & NFR scorecard (`demo_s003.ps1`) | `S-003` | `workspace-infra` | `1–2h` | P0 |
| `TASK-021` | Implement `EngineHandle::set_tx_mute` (`DR-010`), TX-mute DSP atomic & hotkey/login config fields | `S-004` | `noisex-core` | `2.5–4h` | P1 |
| `TASK-022` | Register rebindable global hotkeys & opt-in `--minimized` login auto-launch in `noisex-app` | `S-004`, `S-005` | `noisex-app` | `3.5–6h` | P1 |
| `TASK-023` | Integrate Slice `S-004`/`S-005` hotkeys & login-launch E2E tests (`FLOW-006`) | `S-004`, `S-005` | `noisex-core` | `1.5–3h` | P1 |
| `TASK-024` | Document R2 hotkeys/auto-start in `README.md` & run Slice `S-004`/`S-005` demo (`demo_s004.ps1`) | `S-004`, `S-005` | `workspace-infra` | `1–2h` | P1 |
| `TASK-025` | Studio Dark Evolved reskin — gradient canvas, circular Suppression dial & labeled mode/endpoint cards (`CR-006`) | `S-006` | `noisex-app` | `4–7h` | P1 |

---

## Out of scope for Sprints 1 & 2

- **Milestone M2 (`R2 v1.1`, detailed by `CR-004`):** `S-004` Global Keyboard Hotkeys + TX Mute (`CAP-007`, `TASK-021`..`TASK-024`) and `S-005` Windows Login Auto-Launch `--minimized` (`CAP-008`); signed MSI/Winget installer deferred (no code-signing certificate).

## Time-box definition of done

- [ ] Every in-scope task has `state/completed/TASK-NNN.md` evidence with failing-then-passing test output
- [ ] Reviews approved where `Review required: yes`
- [ ] CI green on `main`; slice demo scripts (`demo_s000.ps1`..`demo_s003.ps1`) pass on integrated `main`
- [ ] Runtime spike measurements (`SPK-001`..`SPK-003`) appended to `execution/spikes.md` and `A-003`/`A-004` closed
- [ ] `state/current_state.md` updated and milestone retrospective logged in `state/learning_log.md`
