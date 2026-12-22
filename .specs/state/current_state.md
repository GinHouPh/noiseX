---
role: project-state-and-handoff-ledger
read: start of EVERY session (immediately after _index.md)
write: only at phase changes, milestone changes, and by the integrator at merge time
owner: AI writes · human reviews
format: short, pruned, no per-session blocks
updated: 2026-12-18 13:15 UTC
---

# Current State

> AI instruction: Read this at the start of every session. It answers four questions: what phase is the project in, what is the active milestone, what is blocked, and what should happen next.
>
> **Do not write per-session progress here.** Session progress belongs in your own message stream and session file (`coordination/messages/`, `coordination/sessions/`). Editing one shared ledger from many agents causes merge conflicts. This file changes rarely.

---

## Quick Context

**Phase:** `maintaining`  <!-- planning | building | releasing | maintaining -->
**Planning stage:** M2 wave complete — R2 delivered on `main` (`CR-004`/`baseline/v1.3`, `CR-006`/`baseline/v1.4`); next-improvement draft `CR-007` pending human decision
**Project profile:** `Standard`  <!-- Light | Standard | Deep, set in P0, see foundation/brief.md -->
**Autonomy level:** `A2`  <!-- A1 guided | A2 gated (default) | A3 autonomous; see agents/human_gates.md -->
**Active milestone:** `M2 — Desktop Ergonomics & Login Launch (R2 v1.1)` complete on `main` (`TASK-021`..`TASK-025` done; `v1.1.0` release tag pending `CR-007` decision)
**Baseline:** `baseline/v1.4`
**Trunk status:** `main` passing `demo_s004.ps1`, `cargo test --workspace`, `cargo clippy -D warnings`, `cargo deny`, `specs.sh check --strict` (`0/0`), and GitHub CI green on completed runs; `v1.0.0` GitHub Release published
**Next recommended action:** Human live VB-Cable UAT (UAT-01..05 + TASK-025 visual walkthrough), then decide draft `CR-007` (v1.1.0 cut / WiX MSI / hygiene).

---

## Open Gates & Pending Decisions

<!-- One line per item. Remove when decided. Format: G# | question | recommended default | asked at -->
*(none — Gates G1, G2, G3 approved; Gate G4 Release approved by Human Project Owner 2026-12-22, `ADR-009`, `v1.0.0` tagged; live VB-Cable UAT waived at G4 as owner-accepted risk)*

---

## Persistent State

### What's working (confirmed)
- **Baseline `baseline/v1.1` Frozen:** Gates `G1` (Scope), `G2` (Architecture), and `G3` (Baseline) approved (`ADR-001`..`ADR-007`, `CR-001`).
- **Host Toolchain Active:** `rustc 1.100.1` (`x86_64-pc-windows-msvc`) and `cargo-deny 0.22.3` verified.
- **Milestone `M0` (`S-000` Walking Skeleton) Complete:** `TASK-001`..`TASK-005` merged and verified on `main` via `demo_s000.ps1`.
- **Milestone `M1` (`S-001`..`S-003`) Complete & Shipped:** `TASK-006`..`TASK-020` merged; `demo_s003.ps1` full MVP scorecard PASSED; Gate G4 approved (`ADR-009`), `v1.0.0` tagged 2026-12-22.

### What's broken or incomplete
- Milestone `M1` feature slices (`S-001` DSP/CLI, `S-002` WASAPI/ASIO + PI Drift + Pipelines, `S-003` Studio Dark `egui` + System Tray) in progress (`TASK-006`..`TASK-020`).

### Active constraints
- Pure Rust engine, DSP, neural inference, resampling, and GUI (`#![forbid(unsafe_code)]` everywhere except audited `noisex-audio::mmcss`).
- Zero heap allocations, mutex locks, or syscalls on real-time audio callbacks (`DR-005`).
- Baseline `baseline/v1` is immutable: any scope, contract, or task change must go through `state/change_requests.md`.

---

## Session Start Checklist

- [ ] Read `AGENTS.md` (once `TASK-001` lands) and `.specs/_index.md`.
- [ ] Read this file; note `Phase: building` and `Active milestone: M0 — Walking Skeleton`.
- [ ] **Build mode:** follow `agents/onboarding.md` & `agents/lifecycle.md`, pick ready work via `bash .specs/tools/specs.sh next`.
- [ ] Implement only within the task's `INCLUDED` scope (`bash .specs/tools/specs.sh scope TASK-NNN`); write tests first; run verification commands from `implementation/infrastructure.md`; record `.specs/state/completed/TASK-NNN.md`.
