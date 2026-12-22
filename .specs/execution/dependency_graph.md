---
tier: 5
role: task-ordering-lanes-and-critical-path
depends-on: execution/tasks.md · execution/milestones.md · architecture/module_map.md
feeds-into: execution/sprint_plan.md
owner: AI-generated · regenerate when tasks.md changes
updated: 2026-12-18
---

# Dependency graph

> AI instruction: This file shows deterministic task ordering, parallel lanes, shared-file ownership, and the critical path. It holds **no** live status (run `bash .specs/tools/specs.sh next` or `status`). Regenerate whenever `execution/tasks.md` changes.

---

## Dependency tree (by milestone & slice)

```text
M0 — S-000 Walking Skeleton
TASK-001 (5-crate workspace + lint/deny + AGENTS.md)
├── TASK-002 (GitHub Actions Windows CI) ───────────────────────┐
└── TASK-003 (AppConfig + EngineController + MockAudioBackend) ─┴──► TASK-004 (S-000 E2E smoke)
                                                                       └──► TASK-005 (S-000 demo)
                                                                              │
      ┌───────────────────────────────────────────────────────────────────────┼───────────────────────────────────────────┐
      ▼ [Lane: noisex-dsp / S-001]                                            ▼ [Lane: noisex-audio / S-002]              ▼ [Lane: noisex-app / S-003]
  TASK-006 (HPF + Gate + Limiter + Eco RNNoise)                           TASK-011 (WASAPI/ASIO + Virtual Cable + MMCSS)  TASK-017 (Theme + WCAG + 6 egui Panels)
      │                                                                       │                                           │
      ▼                                                                       ▼                                           │
  TASK-007 (Max DFNet3 tract-onnx + DspChain + 0-alloc)                   TASK-012 (rtrb Ring + rubato PI Drift Resampler)│
      │                                     │                                 │                                           │
      ▼ [Lane: noisex-cli]                  └────────────────┬────────────────┘                                           │
  TASK-008 (noisex-cli devices/process/bench + WAVs)         ▼ [Lane: noisex-core]                                        │
      │                                                  TASK-013 (RoutingValidator DR-001..003 + ConfigStore + Pipelines)│
      ▼                                                      │                                                            │
  TASK-009 (S-001 FLOW-005 CLI E2E)                          ▼                                                            │
      │                                                  TASK-014 (MicMonitor DR-004 + Hot-Plug DR-009 + Privacy DR-006)  │
      ▼                                                      │                                  │                         │
  TASK-010 (S-001 demo)                                      ▼                                  └────────────┬────────────┘
      │                                                  TASK-015 (S-002 FLOW-002/003 E2E)                   ▼
      │                                                      │                                           TASK-018 (Tray + 0%-GPU Hide + SingleInstance + Live App)
      │                                                      ▼                                               │
      │                                                  TASK-016 (S-002 demo)                               │
      │                                                      │                                               │
      └──────────────────────────────────────────────────────┴───────────────────────┬───────────────────────┘
                                                                                     ▼
                                                                                 TASK-019 (S-003 FLOW-001/004 E2E in noisex-core)
                                                                                     │
                                                                                     ▼
                                                                                 TASK-020 (README.md + S-003 Full MVP Demo & NFR Scorecard)
```

---

## Lanes (parallel work by owner module)

Every lane maps 1-to-1 to a single owner module in `architecture/module_map.md` (save for the `S-000` initial contract skeleton task `TASK-003` which freezes the empty public signatures across `crates/*/src`):

| Lane | Owner module (`module_map.md`) | Tasks | Can start after |
|---|---|---|---|
| `workspace-infra` | `workspace-infra` (`Cargo.toml`, `Cargo.lock`, `.github/**`, `scripts/**`, `README.md`, `AGENTS.md`) | `TASK-001`, `TASK-002`, `TASK-005`, `TASK-010`, `TASK-016`, `TASK-020`, `TASK-024` | — (`TASK-001` starts immediately) |
| `core-skeleton` | Cross-crate `S-000` public contract stubs (`crates/*/src/**`) | `TASK-003` | `TASK-001` |
| `noisex-dsp` | `noisex-dsp` (`crates/noisex-dsp/**`) | `TASK-006` → `TASK-007` | `TASK-005` |
| `noisex-cli` | `noisex-cli` (`crates/noisex-cli/**`, `tests/fixtures/**`) | `TASK-008` → `TASK-009` | `TASK-007` |
| `noisex-audio` | `noisex-audio` (`crates/noisex-audio/**`) | `TASK-011` → `TASK-012` | `TASK-005` *(parallel with `noisex-dsp` & `noisex-app`)* |
| `noisex-core` | `noisex-core` (`crates/noisex-core/**`) | `TASK-004`, `TASK-013` → `TASK-014` → `TASK-015`, `TASK-019`, `TASK-021` → `TASK-023` | `TASK-004` in `M0`; `TASK-013` after `TASK-007` & `TASK-012`; `TASK-021` after `TASK-018` (M2) |
| `noisex-app` | `noisex-app` (`crates/noisex-app/**`, `assets/**`) | `TASK-017` → `TASK-018`, `TASK-022` → `TASK-025` | `TASK-017` after `TASK-005`; `TASK-018` after `TASK-014` & `TASK-017`; `TASK-022` after `TASK-021` (M2); `TASK-025` after `TASK-022` (`CR-006`, same-crate serialization) |

---

## Parallel execution waves

| Wave | Concurrent Tasks (`100%` disjoint `INCLUDED` paths) | Unblocked after | Max parallel agents |
|---|---|---|:-:|
| **Wave 1 (M0 Start)** | `TASK-001` | — | 1 |
| **Wave 2 (M0 Parallel)** | `TASK-002` (`ci.yml`) ∥ `TASK-003` (`crates/**` contract stubs) | `TASK-001` | 2 |
| **Wave 3 (M0 Close)** | `TASK-004` → `TASK-005` | `TASK-002`, `TASK-003` | 1 |
| **Wave 4 (M1 3-Lane Fan-Out)** | `TASK-006` (`noisex-dsp`) ∥ `TASK-011` (`noisex-audio`) ∥ `TASK-017` (`noisex-app` panels) | `TASK-005` | **3** |
| **Wave 5 (M1 Core Engines)** | `TASK-007` (`noisex-dsp` DFNet3) ∥ `TASK-012` (`noisex-audio` drift ring/resampler) | `TASK-006` / `TASK-011` | **2** |
| **Wave 6 (M1 CLI + Orchestrator)** | `TASK-008` (`noisex-cli`) ∥ `TASK-013` (`noisex-core` pipelines & loop guard) | `TASK-007` (+ `TASK-012` for `013`) | **2** |
| **Wave 7 (M1 S-001 Close + Resilience)** | `TASK-009` → `TASK-010` (`S-001` E2E/demo) ∥ `TASK-014` (`noisex-core` monitor & hot-plug) | `TASK-008` / `TASK-013` | **2** |
| **Wave 8 (M1 S-002 Close + Tray App)** | `TASK-015` → `TASK-016` (`S-002` E2E/demo) ∥ `TASK-018` (`noisex-app` tray & live window) | `TASK-014` (+ `TASK-017` for `018`) | **2** |
| **Wave 9 (M1 Final Integration & Demo)** | `TASK-019` → `TASK-020` | `TASK-010`, `TASK-016`, `TASK-018` | 1 |
| **Wave 10 (M2 R2 Ergonomics)** | `TASK-021` → `TASK-022` → `TASK-023` → `TASK-024` | `TASK-018` (shipped `v1.0.0`) | 1 |
| **Wave 11 (M2 Studio Dark Evolved)** | `TASK-025` (`CR-006`, `S-006`) | `TASK-022` | 1 |

---

## Shared-file hotspots & single-owner resolution

| Hotspot path | Tasks touching it | Ordering rule preventing collision |
|---|---|---|
| `Cargo.toml` (root), `Cargo.lock`, `clippy.toml`, `deny.toml` | `TASK-001` only | All workspace dependencies declared upfront in `TASK-001` (`[workspace.dependencies]`); any unexpected crate addition requires `state/change_requests.md` |
| `crates/noisex-dsp/**` | `TASK-003` → `TASK-006` → `TASK-007` | Strictly serialized (`003 → 004 → 005 → 006 → 007`) |
| `crates/noisex-audio/**` | `TASK-003` → `TASK-011` → `TASK-012` | Strictly serialized (`003 → 004 → 005 → 011 → 012`) |
| `crates/noisex-core/src/**` | `TASK-003` → `TASK-013` → `TASK-014` | Strictly serialized (`003 → ... → 013 → 014`) |
| `crates/noisex-app/src/**` | `TASK-003` → `TASK-017` (`theme`, `strings`, `panels/**`) → `TASK-018` (`app`, `tray`, `main`) | Strictly serialized (`003 → 004 → 005 → 017 → 018`) |
| `scripts/demos/demo_s00X.ps1` | `TASK-005`, `TASK-010`, `TASK-016`, `TASK-020`, `TASK-024` | Each demo task owns its own distinct script filename (`demo_s000.ps1`..`demo_s004.ps1`) |

---

## Critical path & Effort / Duration Estimates

```text
TASK-001 (S: 2.0h)
  → TASK-003 (M: 3.5h)
  → TASK-004 (XS: 1.0h)
  → TASK-005 (XS: 0.5h)
  → TASK-006 (M: 4.0h)   [parallel branch TASK-011 (4.5h) → TASK-012 (4.5h) = 9.0h vs 9.5h DSP branch]
  → TASK-007 (M: 5.5h)
  → TASK-013 (M: 5.0h)
  → TASK-014 (M: 4.0h)
  → TASK-018 (M: 4.5h)
  → TASK-019 (S: 2.0h)
  → TASK-020 (S: 1.5h)
  → TASK-021 (S: 3.0h)   [M2 R2 chain: TASK-022 (M: 4.5h) → TASK-023 (S: 2.0h) → TASK-024 (S: 1.5h)]
```

- **Critical path active effort:** `33.5h` nominal (`27–42h` range, `75%` confidence).
- **Total M0 + M1 active effort (all 20 tasks):** `53.0h` nominal (`43–65h` range across `M0: 7–11h` + `M1: 36–54h`, `75%` confidence).
- **Elapsed wall-clock schedule range:**
  - With **2–3 parallel AI agent worktrees** (Waves 2, 4–8): **`1.5–2.5 weeks` elapsed** (`75%` confidence), including spike validation, code review, and human UAT on Windows + VB-Cable.
  - With **1 sequential session**: **`2.5–3.5 weeks` elapsed** (`80%` confidence).
