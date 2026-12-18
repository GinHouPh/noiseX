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

**Phase:** `building`  <!-- planning | building | releasing | maintaining -->
**Planning stage:** P7 — Complete (`baseline/v1` approved at Gate G3)  <!-- P0..P7; only meaningful while Phase = planning -->
**Project profile:** `Standard`  <!-- Light | Standard | Deep, set in P0, see foundation/brief.md -->
**Autonomy level:** `A2`  <!-- A1 guided | A2 gated (default) | A3 autonomous; see agents/human_gates.md -->
**Active milestone:** `M0 — Walking Skeleton` (`S-000`: `TASK-001`..`TASK-005`)
**Baseline:** `baseline/v1`
**Trunk status:** `main` passing `specs.sh check --strict` (`0` failures, `0` warnings)
**Next recommended action:** Ensure Rust `1.87+` (`rustup`, `x86_64-pc-windows-msvc`) is installed on the Windows host, then execute `TASK-001` (`bash .specs/tools/specs.sh next`).

---

## Open Gates & Pending Decisions

<!-- One line per item. Remove when decided. Format: G# | question | recommended default | asked at -->
*(none — Gates G1, G2, and G3 approved; next human gate is Gate G4 Release after Milestone M1)*

---

## Persistent State

### What's working (confirmed)
- **Baseline `baseline/v1` Frozen:** Gates `G1` (Scope), `G2` (Architecture), and `G3` (Baseline) approved (`ADR-001`..`ADR-007`).
- **Complete Tier 0–5 & Operations Specs:** `specs.sh check --strict` passes with `0` failures and `0` warnings; P7 Critic & Builder Dry Run (`TASK-001`, `TASK-006`) approved.
- **Ready Task Queue:** `TASK-001` is unblocked (`todo`) in Milestone `M0` (`S-000` Walking Skeleton).

### What's broken or incomplete
- Host Windows machine needs `rustup` (`rustc` / `cargo` `1.87+` + MSVC C++ linkers) installed before running `TASK-001` verification and M1 runtime spikes (`SPK-001`..`SPK-003`).
- Source code implementation begins at `TASK-001`.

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
