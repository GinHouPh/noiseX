---
tier: entry
role: navigation-manifest-and-regeneration-rules
read: every session, right after AGENTS.md
updated: 2026-12-18
---

# Project index

> AI instruction: Read `AGENTS.md` (repository root) first, then this file. Parse the file map and the regeneration rules before opening anything else. Then read `state/current_state.md` to learn the phase, profile, mode and open gates.

## Project summary

**noiseX** — A real-time, pure-Rust desktop voice-call noise cancellation engine for Windows that routes audio across physical endpoints and virtual audio cables (WASAPI Shared Low-Latency and optional ASIO) through a hybrid classical + neural DSP pipeline (`nnnoiseless` Eco and `DeepFilterNet3` Max) controlled from a lightweight system tray and `egui` desktop UI.

**Stack:** Rust (2024/2021 edition workspace) · `cpal` + `windows-rs` (WASAPI + MMCSS, optional ASIO) · `rtrb` + `rubato` · `nnnoiseless` + `tract-onnx` (`DeepFilterNet3`) + `biquad` · `eframe`/`egui` + `tray-icon` · `%APPDATA%\noiseX\config.toml`

**Profile:** Standard  (see `foundation/brief.md`; component coverage in `foundation/component_catalog.md`)

---

## Vocabulary

| Word | Means |
|---|---|
| **Tier** | A layer of spec documents (0 foundation … 5 execution). Upstream tiers govern downstream tiers. |
| **Profile** | Project size: Light, Standard or Deep. Decides which files and gates are required. |
| **Mode** | What the session is doing: **Plan** (create/revise specs), **Build** (implement one task), **Release** (verify and hand off). |
| **Gate** | A point where a human decides: G1 Scope, G2 Architecture, G3 Baseline, G4 Release. |
| **Slice** | A user-visible capability cut through all layers; the unit of planning order. |

---

## Spec file map

Legend for Profile columns: ● required · ○ if applicable · – not needed.

### Tier 0 — Foundation (human owned)

| File | L | S | D | Contains | Read when |
|---|:-:|:-:|:-:|---|---|
| `foundation/brief.md` | ● | ● | ● | Vision, goals, success metrics, constraints, stakeholders, budgets, profile, autonomy | Always, first |
| `foundation/glossary.md` | ○ | ● | ● | Canonical terms | Before writing any spec or code |
| `foundation/assumptions.md` | ● | ● | ● | Assumptions and open questions | Planning; when a fact is uncertain |
| `foundation/risks.md` | ○ | ● | ● | Risk register and mitigations | Planning; before risky tasks |
| `foundation/research.md` | – | ○ | ● | Market, technical, legal and feasibility research | Planning (P1–P4) |
| `foundation/component_catalog.md` | ● | ● | ● | Checklist of planning components and where each lives | P0 (to choose scope), P7 (completeness check) |

### Tier 1 — Domain

| File | L | S | D | Contains | Read when |
|---|:-:|:-:|:-:|---|---|
| `domain/capabilities.md` | ● | ● | ● | Objectives → capabilities (MoSCoW), scope | Planning; tracing |
| `domain/user_stories.md` | ● | ● | ● | Roles, stories, acceptance criteria | Generating tasks and tests |
| `domain/domain_rules.md` | ○ | ● | ● | Business invariants | Before business logic |
| `domain/workflows.md` | – | ○ | ● | Business processes, state machines | Before workflow logic |
| `domain/nfr.md` | ○ | ● | ● | Measurable quality targets | Design and verification |

### Tier 2 — Architecture

| File | L | S | D | Contains | Read when |
|---|:-:|:-:|:-:|---|---|
| `architecture/system_design.md` | ● | ● | ● | Options, chosen design, cross-cutting concerns, integrations | Designing; debugging architecture |
| `architecture/module_map.md` | ○ | ● | ● | Modules, ownership and dependency rules | Slicing work; scope boundaries |
| `architecture/data_model.md` | ● | ● | ● | Entities, relationships, lifecycle, classification | Before schema or API changes |
| `architecture/security_model.md` | ● | ● | ● | Auth, permissions, threats, secrets, privacy | Before auth or endpoint code |

### Tier 3 — Contracts (frozen at baseline; change only by protocol)

| File | L | S | D | Contains | Read when |
|---|:-:|:-:|:-:|---|---|
| `contracts/api_contracts.md` | ○ | ● | ● | Endpoints, schemas, integrations, CLI | Backend routes; client calls |
| `contracts/database_schema.md` | ○ | ● | ● | Tables, indexes, migrations | DB code |
| `contracts/ui_contracts.md` | ○ | ○ | ● | Components, state, routes | Frontend components |
| `contracts/design_system.md` | – | ○ | ○ | Tokens, components, accessibility | UI work |
| `contracts/user_flows.md` | – | ○ | ○ | Screens and journeys | UI work |

### Tier 4 — Implementation guides

| File | Contains | Read when |
|---|---|---|
| `implementation/coding_standards.md` | Naming, formatting, reviews | Before any code |
| `implementation/backend_guide.md` | Structure and service patterns | Backend code |
| `implementation/frontend_guide.md` | Component, routing, state patterns | Frontend code |
| `implementation/infrastructure.md` | **Project commands**, environments, CI/CD, observability, backup, release | Any command; deploy configs |
| `implementation/testing_strategy.md` | Test pyramid, data, non-functional tests | Writing tests |

### Tier 5 — Execution

| File | L | S | D | Contains | Read when |
|---|:-:|:-:|:-:|---|---|
| `execution/milestones.md` | ● | ● | ● | Milestones and slices | Planning; reviews |
| `execution/tasks.md` | ● | ● | ● | Task contracts (definitions only, no live status) | Claiming; implementing |
| `execution/dependency_graph.md` | ○ | ● | ● | Ordering, lanes, critical path | Ordering work |
| `execution/sprint_plan.md` | ○ | ○ | ● | Time-boxed allocation | Sprint start |
| `execution/spikes.md` | ○ | ● | ● | Experiments on unknowns | Planning; risky areas |

### Authoring guides (Plan mode only; Build sessions never read these)

| File | Guides | Read when |
|---|---|---|
| `guides/architecture.md` | The 26 architecture components, depth rules, critic checklist | Writing `architecture/system_design.md` (P4) |

Spec files that have a guide carry a **Coverage** table at the top (`authoring-guide:` in the front matter). More guides are added area by area.

### Coordination, agents, state, operations

| File | Contains | Read when |
|---|---|---|
| `coordination/protocol.md` | Claims (`claim/TASK-NNN` branches), leases, scope, merge authority | Before claiming any task |
| `coordination/task_board.md` | Derived snapshot of status (never the source of truth) | Picking work |
| `coordination/agent_registry.md` | Session file format; `coordination/sessions/` | Session start and exit |
| `coordination/messages/` | Append-only per-session message streams | Announcing events |
| `agents/onboarding.md` · `lifecycle.md` · `task_execution.md` | Build-mode bootstrap and loop | Build mode |
| `agents/planning_pipeline.md` | Plan-mode runbook P0–P7 | Plan mode |
| `agents/roles.md` | Roles, write ownership, model routing | Choosing a role |
| `agents/human_gates.md` | Gate templates, autonomy levels, question rules | Any human interaction |
| `agents/plan_validation.md` | Validators and critic checklist | Before every gate |
| `agents/verification.md` | DoD, evidence file, review | Before submitting work |
| `agents/communication.md` · `conflict_resolution.md` | Message schemas; recovery rules | Messaging; conflicts |
| `state/current_state.md` | Phase, profile, gates, baseline | Every session |
| `state/decisions_log.md` | ADRs | Before architectural change |
| `state/change_requests.md` | Change control with impact analysis | Any scope, contract or plan change |
| `state/traceability.md` | Derived requirement-to-evidence matrix | Impact analysis; release |
| `state/known_issues.md` | Defects and debt | Before touching affected areas |
| `state/learning_log.md` | Retrospectives and calibration | Milestone end; new project start |
| `state/completed/` | One `TASK-NNN.md` evidence file per finished task (the "done" marker) | Verification; board derivation |
| `operations/release_plan.md` · `runbook.md` · `handoff.md` | Release readiness, operations, handover | Release mode |
| `tools/specs.sh` | Optional helper: `check status next claim release scope messages` | Anywhere a command is listed |

---

## Regeneration rules

> If an upstream file changes, regenerate or review everything downstream, and record the change (`state/change_requests.md`). Do not edit derived files by hand. Derived files: `task_board.md`, `traceability.md`, `README.md` setup section, API reference.

```
brief.md                → review everything; goals/constraints/profile changes need human approval
glossary.md             → review all files for term consistency
assumptions.md          → re-check the dependents of any assumption that was disproved
risks.md / research.md  → review system_design, nfr, spikes, milestones order
capabilities.md         → user_stories, milestones, traceability, tasks
user_stories.md         → tasks, testing_strategy, user_flows, traceability, release_plan UAT
domain_rules.md         → api_contracts validation, database_schema constraints, tests, tasks that Govern it
workflows.md            → domain_rules, api_contracts, user_flows, tests
nfr.md                  → system_design, infrastructure, testing_strategy (non-functional tests), release_plan
system_design.md / ADR  → module_map, data_model, security_model, contracts, implementation guides, infrastructure; reopen only dependents of the changed decision
module_map.md           → scope boundaries in tasks, dependency_graph, lanes
data_model.md           → database_schema, api_contracts, ui_contracts, tests
security_model.md       → api_contracts (auth), backend_guide, tests, runbook, release_plan checks
database_schema.md      → migrations tasks, backend_guide, tests
api_contracts.md        → ui_contracts, testing_strategy (contract tests), tasks; notify consumer sessions (CONTRACT_CHANGE_APPLIED)
ui_contracts.md / design_system.md / user_flows.md → frontend tasks, UI tests
infrastructure.md       → CI, runbook, README, every task's verification command
milestones.md           → tasks, dependency_graph, sprint_plan
tasks.md                → dependency_graph, task_board (derived), traceability
```

Targeted replan: change the smallest affected set; never regenerate the whole plan for one edit. Tasks already `done` are not regenerated; create a follow-up task instead.

---

## Two modes at a glance

**Plan mode** (spec creation and revision) — follow `agents/planning_pipeline.md`: P0 triage → P1 discovery → P2 scope (**G1**) → P3 research and spikes → P4 architecture (**G2**) → P5 contracts → P6 slicing and tasks → P7 validation and baseline (**G3**). Light profile skips G2 and presents architecture inside G3.

**Build mode** (one task at a time) — follow `agents/lifecycle.md`:
1. `bash .specs/tools/specs.sh next` (or read the derived board) to pick an unblocked task.
2. `claim` it (atomic via `claim/TASK-NNN` branch).
3. Read only the task's `Spec refs` and `Context pack`.
4. Write tests first, then implement inside `Scope boundary`.
5. Run the verification commands from `implementation/infrastructure.md`.
6. Write `state/completed/TASK-NNN.md` evidence, open a PR, release the claim.

**Release mode** — follow `agents/verification.md` and `operations/release_plan.md`; Gate G4 is always human.
