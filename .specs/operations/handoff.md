---
tier: ops
role: handoff-pack
depends-on: operations/release_plan.md · operations/runbook.md · all specs
feeds-into: state/learning_log.md
owner: AI-drafted at release · human-reviewed
updated: 2026-12-18
---

# Handoff pack (`noiseX`)

> AI instruction: Finalize version and measured scorecard links here at Gate G4 (`Release mode`) so any future engineer or maintainer can build, operate, and extend `noiseX` without prior session history.

---

## 1. What is delivered (`v1.0.0`, shipped at Gate G4 2026-12-22)

- **Product:** `noiseX` (`noiseX.exe` Windows desktop tray & `egui` engine + `noisex-cli.exe` offline WAV & benchmark CLI).
- **Version:** `v1.0.0` (git tag on `main`, Gate G4 approval `ADR-009`).
- **Goal & scorecard:** `.specs/operations/release_plan.md` §6 (`OBJ-001`..`OBJ-005`) — all MET with measured values in `state/completed/TASK-020.md` / `MILESTONE-M1.md` (Eco 23 ms/26.7 dB, Max 33 ms/36.7 dB, `noiseX.exe` 13.8 MB).
- **Baseline tags:** `baseline/v1` (G3), `baseline/v1.1` (`CR-001`), `baseline/v1.2` (`CR-002`); release tag `v1.0.0` (G4).
- **Deferred:** live VB-Cable UAT (UAT-01..05) waived at G4 as owner-accepted risk — perform post-release dogfooding.

## 2. How to build and run

| Need | Where documented |
|---|---|
| Exact build, test, lint, coverage, and run commands | `.specs/implementation/infrastructure.md` → Project commands (and `README.md` once generated in `TASK-019`) |
| Optional ASIO build (`CPAL_ASIO_DIR` + `--features noisex-audio/asio`) | `.specs/implementation/infrastructure.md` & `.specs/execution/spikes.md` (`SPK-003`) |
| Packaging, rollback, and VB-Cable troubleshooting | `.specs/operations/runbook.md` |
| Configuration schema (`%APPDATA%\noiseX\config.toml`) | `.specs/contracts/database_schema.md` |

## 3. Documentation map

| Document | Audience | Location |
|---|---|---|
| Product Brief & Non-Goals | Owner & Engineers | `.specs/foundation/brief.md`, `.specs/domain/capabilities.md` |
| System Architecture & ADRs | Engineers | `.specs/architecture/system_design.md`, `.specs/state/decisions_log.md` |
| Crate Boundaries & Dependency Rules | Engineers / Agents | `.specs/architecture/module_map.md` |
| Rust Engine & CLI Reference | Developers | `.specs/contracts/api_contracts.md` |
| End-User VB-Cable Call Setup Guide | End Users | `README.md` (`TASK-019`) & `.specs/operations/runbook.md` |

## 4. Maintenance & extension guide

- **Adding a new neural denoiser (e.g., `DeepFilterNet4`):** Implement `noisex_dsp::DenoiserStage` (`process_frame_48k`, `latency_samples`, `reset`) in `crates/noisex-dsp`, verify `0` allocations in `realtime_no_alloc.rs`, and add the variant to `DenoiserProfile`.
- **Adding a new OS audio backend (e.g., future Linux PipeWire or macOS CoreAudio):** Implement `noisex_audio::AudioBackend` in `crates/noisex-audio` without modifying `noisex-dsp` or `noisex-core`.
- **Dependency cadence:** Run `cargo deny check` and `noisex-cli bench --profile both --assert-budgets` on every dependency upgrade.

## 5. Open items & post-v1.0 roadmap

- **Release R2 (`Milestone M2`, detailed by `CR-004` / `baseline/v1.3`):** `S-004` Rebindable Global Keyboard Hotkeys + TX Mute (`CAP-007`) and `S-005` Windows Login Auto-Launch `--minimized` (`CAP-008`); signed installer deferred (no code-signing certificate).
- **Tracked tech debt:** `.specs/state/known_issues.md` (`ISSUE-001`..`ISSUE-003`).
- **Risk register:** `.specs/foundation/risks.md` (`R-001`..`R-007`).
- **Assumptions register:** `.specs/foundation/assumptions.md` (`A-003`, `A-004` runtime closures tracked by `TASK-007` and `TASK-012`).

## 6. Ownership

| Area | Owner | Notes |
|---|---|---|
| Product Scope, Gates G1–G4 & Live Call UAT | Human Project Owner | Final authority on scope, baseline tags, and release |
| Spec & Build Execution (`noisex-*` crates) | AI Coding Agents + Human Reviewer | Coordinated via `.specs/coordination/protocol.md` |

## 7. Traceability export

See `.specs/state/traceability.md` for full Objective → Capability → Story/Rule/NFR → Slice → Task → Test mapping.
