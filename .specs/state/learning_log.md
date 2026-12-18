---
role: retrospectives-and-calibration
format: append-only — one entry per slice, milestone or incident
read: at each milestone retrospective and at the start of P0 on a new project of similar type
owner: AI appends · human reviews
updated: 2026-12-18
---

# Learning log

> AI instruction: After every slice, milestone, or validation cycle, record calibration and lessons here.

---

## Calibration table (update at each milestone)

| Task type | Estimated (median hours) | Actual (median hours) | Ratio | Samples |
|---|---|---|---|---|
| Rust DSP stage & zero-alloc tests | `4.5h` | — | — | 0 |
| Windows audio backend & ring/resampler | `4.5h` | — | — | 0 |
| Core pipeline orchestrator & state machines | `4.5h` | — | — | 0 |
| `eframe`/`egui` + `tray-icon` UI | `4.5h` | — | — | 0 |
| Integration E2E & demo scripts | `1.5h` | — | — | 0 |

## Reusable knowledge (offer at the next P0)

| Item | Type | Applies to project types | Location |
|---|---|---|---|
| Lookahead-aligned wet/dry blend (`CR-003`) prevents phase comb-filtering on neural voice denoisers | DSP pattern | Real-time audio / VST / voice engines | `domain/domain_rules.md` (`CR-003`) |
| `DeepFilterNet3_ll_onnx` + `tract-onnx 0.23` avoids unmaintained 2022 `deep_filter 0.2.5` crate and C++ DLL bloat | Stack / ADR | Pure-Rust speech enhancement | `state/decisions_log.md` (`ADR-003`, `ADR-006`) |
| `rubato 5.1.1` requires MSRV `1.87+`; always inspect upstream `Cargo.toml` `rust-version` during P5 | Lesson | Rust audio workspaces | `execution/spikes.md` (`SPK-002`) |

---

## Entries

## LOG-001: Planning Pipeline P0–P7 Validation & Dry-Run Calibration   Date: 2026-12-18
Estimate vs actual: Planning completed across 3 human gate checkpoints (`G1`, `G2`, `G3`).
First-pass critic findings resolved:
- **G1 Critic (6 findings → resolved in Cycle 2):** Standardized stakeholder role on `US-010`, added measurable VAD gate decay envelope (`80 ms`, `≥ 20 dB`), added multi-ASIO single-process guard (`DR-003`) and `Mic Monitor` virtual-cable loop guard (`DR-002`).
- **G2 Critic (12 findings → resolved in Cycle 2):** Pinned `192`-frame (`4.0 ms`) WASAPI period + `240`-frame (`5.0 ms`) drift ring midpoint so `CR-005` latency sums deterministically to `23.0 ms` (`Eco` `≤ 25 ms`) and `33.0 ms` (`Max` `≤ 35 ms`).
- **P7 Whole-Plan Critic & Builder Dry Run (6 findings → resolved in Cycle 2):** Initialized git (`git init -b main`) prior to Gate G3 baseline tagging, embedded exact `[workspace.dependencies]` / `clippy.toml` / `deny.toml` / `AGENTS.md` bootstrap specs in `implementation/infrastructure.md` so `TASK-001` passes strict isolated dry-run, and aligned every task's `Lane` 1-to-1 with a single `architecture/module_map.md` owner module.
Assumptions confirmed: `A-001`, `A-002`, `A-005`, `A-006`, `A-007`. Open for M1 runtime spike verification once `rustup 1.87+` is installed: `A-003` (`SPK-001`), `A-004` (`SPK-002`).
