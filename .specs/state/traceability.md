---
role: requirements-traceability-matrix
format: generated view — regenerate; do not hand-edit rows
read: when assessing the impact of a change, checking coverage, or preparing a release
owner: AI regenerates (planner or verifier)
updated: 2026-12-18
---

# Traceability matrix

> AI instruction: This is a **derived view** tracing every Objective → Capability → User Story / Domain Rule / NFR → Slice → Tasks → Automated Tests → Completion Evidence. Regenerate at the end of P6, at each milestone exit, on any change request, and before Gate G4.

**Chain:** Objective → Capability → Story / Requirement → Slice → Task → Test → Evidence.

---

## How to regenerate

1. Objectives (`OBJ-001`..`OBJ-005`) and Capabilities (`CAP-001`..`CAP-006`) from `domain/capabilities.md`.
2. User Stories (`US-001`..`US-010`) from `domain/user_stories.md`; Domain Rules (`DR-001`..`DR-009`, `CR-001`..`CR-005`) from `domain/domain_rules.md`; NFRs (`NFR-001`..`NFR-012`) from `domain/nfr.md`.
3. Slices (`S-000`..`S-003`) from `execution/milestones.md`; Tasks (`TASK-001`..`TASK-020`) from `execution/tasks.md` (`Governs`, `Tests first`).
4. Evidence (`Done?`) derived from `.specs/state/completed/TASK-NNN.md`.

## Matrix

| Objective | Capability | Story / NFR / Rule | Slice | Tasks | Tests | Done (evidence)? |
|---|---|---|---|---|---|---|
| Foundation | `CAP-005`, `CAP-006` | Walking Skeleton (`ADR-002`, `ADR-005`, `ADR-006`) | `S-000` | `TASK-001`, `TASK-002`, `TASK-003`, `TASK-004`, `TASK-005` | `crates/noisex-core/tests/e2e_s000_smoke.rs`, `scripts/demos/demo_s000.ps1` | ☐ |
| `OBJ-003`, `OBJ-004` | `CAP-001` | `US-001` (`Eco` & `Max` profiles, `0–100%` strength, `CR-003`) | `S-001`, `S-003` | `TASK-006`, `TASK-007`, `TASK-009`, `TASK-010`, `TASK-017`, `TASK-020` | `crates/noisex-dsp/tests/snr_quality.rs`, `crates/noisex-dsp/tests/realtime_no_alloc.rs` | ☐ |
| `OBJ-003` | `CAP-001` | `US-002` (`80 Hz` HPF, VAD Gate, Soft Limiter, `5 ms` Bypass, `DR-007`) | `S-001`, `S-003` | `TASK-006`, `TASK-007`, `TASK-009`, `TASK-017`, `TASK-020` | `crates/noisex-dsp/tests/nan_and_denormal_guard.rs`, `crates/noisex-dsp/tests/realtime_no_alloc.rs` | ☐ |
| `OBJ-001`, `OBJ-002` | `CAP-002` | `US-003` (`OutboundOnly`, `InboundOnly`, `Bidirectional`, PI Drift `CR-004`, MMCSS) | `S-002`, `S-003` | `TASK-011`, `TASK-012`, `TASK-013`, `TASK-015`, `TASK-016`, `TASK-017`, `TASK-020` | `crates/noisex-audio/tests/drift_stability.rs`, `crates/noisex-core/tests/e2e_flow002_bidirectional_and_loop_guard.rs` | ☐ |
| `OBJ-004` | `CAP-002` | `US-004` (Switchable RX `MonoCentered` `CR-001` & `DualStereo` `>30 dB` panning) | `S-002`, `S-003` | `TASK-013`, `TASK-015`, `TASK-017`, `TASK-020` | `crates/noisex-core/tests/e2e_flow003_asio_hybrid_and_dual_stereo.rs` | ☐ |
| `OBJ-005` | `CAP-003` | `US-005` (WASAPI + feature-gated ASIO discovery & Virtual Cable badges) | `S-002`, `S-003` | `TASK-011`, `TASK-015`, `TASK-016`, `TASK-017`, `TASK-020` | `crates/noisex-audio/tests/virtual_cable_detection.rs`, `crates/noisex-core/tests/e2e_flow003_asio_hybrid_and_dual_stereo.rs` | ☐ |
| `OBJ-005` | `CAP-003` | `US-006`, `DR-001`, `DR-002`, `DR-003` (`Feedback Loop Guard` & Multi-ASIO Guard) | `S-002`, `S-003` | `TASK-013`, `TASK-015`, `TASK-016`, `TASK-017`, `TASK-020` | `crates/noisex-core/tests/routing_validator.rs`, `crates/noisex-core/tests/e2e_flow002_bidirectional_and_loop_guard.rs` | ☐ |
| `OBJ-002` | `CAP-003` | `US-007`, `DR-009`, `NFR-008` (`≤ 250 ms` unplug detect, `≤ 3.0 s` auto-resume, fault isolation) | `S-002`, `S-003` | `TASK-013`, `TASK-014`, `TASK-015`, `TASK-018`, `TASK-020` | `crates/noisex-core/tests/hotplug_recovery.rs`, `crates/noisex-core/tests/e2e_flow004_hotplug_and_tray_lifecycle.rs` | ☐ |
| `OBJ-001`, `OBJ-005` | `CAP-004` | `US-008`, `DR-004`, `CR-002`, `CR-005` (`≤ 2`-click `"Test Mic"`, `60 s`/hide auto-off, Live Diagnostics) | `S-002`, `S-003` | `TASK-014`, `TASK-017`, `TASK-018`, `TASK-019`, `TASK-020` | `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs` | ☐ |
| `OBJ-004`, `OBJ-005` | `CAP-005` | `US-009`, `DR-008`, `NFR-005`, `NFR-009`, `NFR-010` (Compact `egui`, 0%-GPU Tray, `<80 MB` RAM, `config.toml`) | `S-002`, `S-003` | `TASK-013`, `TASK-017`, `TASK-018`, `TASK-019`, `TASK-020` | `crates/noisex-core/tests/config_persistence.rs`, `crates/noisex-app/tests/theme_accessibility.rs`, `crates/noisex-app/tests/tray_idle_and_mem.rs`, `crates/noisex-core/tests/e2e_flow004_hotplug_and_tray_lifecycle.rs` | ☐ |
| `OBJ-001`, `OBJ-003`, `OBJ-004` | `CAP-006` | `US-010`, `NFR-001`, `NFR-003`, `NFR-004` (`noisex-cli devices / process / bench`) | `S-001` | `TASK-008`, `TASK-009`, `TASK-010`, `TASK-020` | `crates/noisex-cli/tests/e2e_flow005_cli_commands.rs`, `crates/noisex-cli/tests/bench_rtf.rs` | ☐ |
| `OBJ-001`, `OBJ-002` | `CAP-001`, `CAP-002` | `DR-005`, `NFR-006` (Zero heap allocations & zero locks on real-time audio threads) | `S-001`, `S-002` | `TASK-006`, `TASK-007`, `TASK-012` | `crates/noisex-dsp/tests/realtime_no_alloc.rs`, `crates/noisex-audio/tests/drift_stability.rs` | ☐ |
| `OBJ-005` | Whole system | `DR-006`, `NFR-007`, `NFR-011`, `NFR-012` (Zero network, volatile PCM, permissive licenses, `<800 ms` boot, `≥80%` cov) | `S-000`..`S-003` | `TASK-001`, `TASK-002`, `TASK-005`, `TASK-014`, `TASK-018`, `TASK-020` | `crates/noisex-core/tests/privacy_fs_guard.rs`, `clippy.toml`, `deny.toml`, `.github/workflows/ci.yml` | ☐ |

---

## Coverage verification summary (P6/P7 audit)

- **Objectives covered:** `5 / 5` (`OBJ-001`..`OBJ-005`)
- **MVP Capabilities covered:** `6 / 6` (`CAP-001`..`CAP-006`; `CAP-007` & `CAP-008` explicitly scheduled in `M2` / `R2`)
- **Must User Stories covered:** `10 / 10` (`US-001`..`US-010`)
- **Domain & Calculation Rules covered:** `14 / 14` (`DR-001`..`DR-009`, `CR-001`..`CR-005`)
- **Must NFRs covered:** `12 / 12` (`NFR-001`..`NFR-012`)
- **Orphan tasks (tasks governing no requirement):** `0 / 20`

## Standard queries (answer these from the matrix)

| Question | How |
|---|---|
| Which tasks implement requirement X? | Rows where the Story / NFR / Rule column names X |
| Which Must requirements have no task? | Stories with an empty Tasks cell (`0` empty cells) |
| Which tasks have no governing requirement? | Tasks absent from every row (`0` orphan tasks) |
| Which slices lack acceptance tests? | Rows with an empty Tests cell (`0` empty cells) |
| What is affected if contract Y changes? | Follow `_index.md` regeneration rules + tasks citing Y in `Spec refs` |
| Which objectives are not yet satisfied? | Objectives with any row whose `Done` cell is `☐` |
