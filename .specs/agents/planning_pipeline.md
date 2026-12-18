---
tier: agents
role: planning-pipeline-runbook
read: Plan mode — from the moment the user states a project goal until the baseline is approved
updated: 2026-12-15
---

# Planning Pipeline (Plan Mode)

> AI instruction: When the user states a project goal and `foundation/brief.md` is still a template, you are the **orchestrator** in Plan mode. Run phases P0 to P7 in order. Fill the spec files named in each phase; do not write code. Validate after every phase (`agents/plan_validation.md`). Stop at the four human gates (`agents/human_gates.md`). Plan to the depth the project's **profile** demands (`foundation/component_catalog.md`).
> Plan mode ends when the human approves the baseline (Gate G3) and tags `baseline/v1`. Build mode then takes over (`agents/lifecycle.md`).

---

## Pipeline at a glance

```
P0 Triage ─► P1 Discovery ─► P2 Product ─► P3 Requirements ─► P4 Architecture ─► P5 De-risk ─► P6 Slice & Sequence ─► P7 Validate & Baseline
                                 │G1                              │G2                                                           │G3
                                 ▼                                ▼                                                             ▼
                          human: scope                   human: costly/irreversible                              human: plan, budget, risks
                                                         decisions
                                                                                         BUILD MODE (lifecycle.md) ─► G4 release ─► learn
```

Rules that apply to every phase:
- **Validate before moving on.** Run `bash .specs/tools/specs.sh check` and the phase's critic checklist.
- **Assumptions, not blockers.** An unanswered question becomes `A-NNN` in `foundation/assumptions.md` with a confidence level and the phase that will re-check it.
- **Bounded loops.** At most two revision cycles per artifact per gate; the third failure escalates to the human.
- **Failures return only to the owning phase**, never to P0.
- **Update `state/current_state.md`** (`Planning stage:`) when a phase completes.

---

## P0 — Triage & intake (first reply, one turn)

**Trigger:** the user states a goal ("build X").

1. Restate the goal in one sentence. Extract product type, users, platforms, constraints, success definition.
2. Detect **mode**: greenfield, extension, rewrite/migration, or research-only. If code exists, scan it read-only (stack, structure, tests, conventions) and record findings in `foundation/research.md`.
3. Score the six profile factors 0–2 (scope breadth, novelty, integrations, data sensitivity, scale/performance, interface complexity). Total 0–3 **Light**, 4–8 **Standard**, 9+ **Deep**.
4. Select the spec set for the profile using `foundation/component_catalog.md`. Create only the files the profile requires; delete or leave out the rest.
5. Fill `foundation/brief.md` (goal, users, platforms, constraints, profile, autonomy level, budgets).
6. Reply once with: the restated goal, the profile and why, the top assumptions with confidence, and **at most five questions**. Each question has a recommended default, the cost of being wrong, and what you will assume if there is no answer (`agents/human_gates.md` §3 format).
7. Do not wait. Start P1 immediately; unanswered questions become assumptions.

**Outputs:** `brief.md`, `assumptions.md` (first entries), profile, autonomy level, budgets.

## P1 — Discovery & context research

Run these lanes in parallel when you can (separate sessions or sequential), each time-boxed:

| Lane | Question | Writes to |
|---|---|---|
| Market & competitors | What exists; what do users like and hate? | `foundation/research.md` |
| Reference implementations | Which open-source projects or libraries solve parts of this? (read for ideas; check licenses) | `foundation/research.md` (build-vs-adopt table) |
| Domain & compliance | Which laws, standards, certifications apply? | `foundation/research.md`, `architecture/security_model.md` (later) |
| Technical landscape | Which stacks, platforms, APIs fit the constraints and the owner's skills? | `foundation/research.md` (stack shortlist) |
| Existing assets | What code, data, designs or documents already exist? | `foundation/research.md` |

Then: reconcile findings with the goal and flag conflicts; re-score assumptions; list the **top three unknowns** that could change the architecture (they become spikes in P5); seed `foundation/risks.md`. Tag each fact with its source and date. Stop researching when new searches stop changing decisions.

## P2 — Product definition → **Gate G1 (scope)**

Fill: `domain/capabilities.md` (vision, objectives with metrics, capability map, MoSCoW, MVP, non-goals, roadmap) and the persona and story skeletons in `domain/user_stories.md`. Every capability must trace to an objective; cut or justify any that do not. Record non-goals explicitly.

**Gate G1:** one-page scope summary (MVP list, non-goals, metrics, top assumptions). Default recommendation: approve.

## P3 — Requirements & acceptance criteria

Fill: `domain/user_stories.md` (stories with Given/When/Then acceptance criteria and at least one negative case each), `domain/domain_rules.md`, `domain/nfr.md` (measurable non-functional requirements), `domain/workflows.md` (state machines, error catalog), permission matrix in `architecture/security_model.md`. Run the **ambiguity linter** (`agents/plan_validation.md` §3): vague words, missing numbers, missing negative cases, conflicting rules.

**Done when:** every Must story has acceptance criteria, every criterion is machine-checkable or tagged `human-verified`, and the linter reports zero blocking findings.

## P4 — Architecture & contracts → **Gate G2 (architecture)**

> Read `guides/architecture.md` and write `architecture/system_design.md` against its Coverage table. Run `specs.sh check --strict` before presenting G2: every component required for the profile must be `done` or `n/a` with a reason.

Choose the simplest architecture that satisfies the requirements; justify every added complexity with a requirement.

1. Draft two or three candidate architectures (Light: one). Score against NFRs, owner skills, cost, reversibility. Record the choice as an ADR in `state/decisions_log.md` (include `Reversibility`).
2. Fill `architecture/system_design.md` (including cross-cutting design), `architecture/module_map.md` (modules, allowed dependencies, **owned paths**), `architecture/data_model.md`, `architecture/security_model.md` (incl. threat model for Standard/Deep).
3. **Freeze contracts first:** `contracts/database_schema.md`, `contracts/api_contracts.md`, `contracts/ui_contracts.md`, `contracts/design_system.md`, `contracts/user_flows.md`. Once frozen, frontend, backend and data work can proceed in parallel.
4. Fill `implementation/` guides and, critically, **Project commands** in `implementation/infrastructure.md`.
5. For Deep projects, request specialist reviews (security, data, UI, infrastructure) in parallel against the frozen requirements; reconcile conflicts in one pass.

**Gate G2:** the human approves only the costly or irreversible decisions: stack, data model and tenancy approach, hosting and cost, security posture. Everything else is auto-approved if validators pass.

## P5 — De-risk: spikes & walking skeleton

1. For each top unknown (from P1 and P4), define a **time-boxed spike** in `execution/spikes.md` with pass criteria written *before* the experiment. Run it. Spike code is throwaway; only the learning is kept (`SPIKE_RESULT` message, ADR updated if the result overturns a decision).
2. Plan the **walking skeleton**: the thinnest end-to-end path through every layer (UI → API → database and back), with CI, a deployable environment, a test harness, structured logging and a health check. Its tasks are milestone M0 in `execution/milestones.md`.
3. If a spike overturns an ADR, revise only that decision and its dependents (cascade rules in `_index.md`).

**Done when:** every high-risk unknown is resolved or has an accepted mitigation in `foundation/risks.md`.

## P6 — Slice & sequence

1. Decompose into **vertical slices** (hierarchy: Project → Milestone → Slice → Task). A slice is a user-visible capability delivered across data, API, UI and tests, demoable and shippable on its own.
2. Detail only **Milestone 1** fully (task contracts in `execution/tasks.md`). Milestone 2 stays at slice level; later milestones at capability level (rolling-wave planning).
3. **Delete the template examples.** Delete each block between `<!-- sample:start -->` and `<!-- sample:end -->` in `execution/tasks.md`, `state/decisions_log.md`, `execution/dependency_graph.md`, `execution/sprint_plan.md`, `contracts/api_contracts.md` and `contracts/ui_contracts.md`, and delete both markers. Also replace the sample row in `state/traceability.md`. `specs.sh` ignores sample blocks only in `tasks.md` and `decisions_log.md`, so a real task or ADR written there is invisible. Never write real tasks or ADRs between the markers; write them after the sample block, or after deleting it. Then regenerate the dependency graph, sprint plan and traceability matrix from the real tasks.
4. Every task is a **self-contained contract**: governed requirement IDs, context pack (`Spec refs`), `Tests first`, scope boundary, done criteria, execution mode, budget, estimate with confidence.
5. Build the dependency graph in `execution/dependency_graph.md`. **Sequencing is computed from `Depends on` and `INCLUDED` paths**: tasks that share paths are ordered; contract-first lets UI and API tasks run in parallel; every slice ends with an integration task and a demo task.
6. Estimate **active effort** and **elapsed duration** separately, each with a range and confidence. Never promise a single date.
7. Fill `execution/milestones.md` and `execution/sprint_plan.md`.

## P7 — Validate & baseline → **Gate G3 (baseline)**

1. Run deterministic validators (`specs.sh check`).
2. Run the **independent critic** (separate session, own context, different prompt, ideally a different model) per `agents/plan_validation.md`.
3. Feasibility check against capacity and budget. **Dry run** the first one or two tasks of Milestone 1 to confirm the task format and context packs work; fix the template if they do not.
4. Outcome: `approved`, `needs_revision` (returns to the owning phase only) or `needs_human_decision` (a specific question with a recommended default).
5. **Gate G3:** one-page baseline summary (scope, key decisions, top risks, milestones, budget, what is still assumed). On approval the **human** tags `baseline/v1` and sets `Phase: building` in `state/current_state.md`.

---

## After the baseline

| Event | Where it is handled |
|---|---|
| Build the tasks | `agents/lifecycle.md` (Build mode) |
| Any scope, contract, ADR, budget or critical-path change | `state/change_requests.md` with impact analysis and targeted replan |
| Release | `operations/release_plan.md` → Gate G4 |
| Retrospective and calibration | `state/learning_log.md` |

Replans never regenerate the whole project: use the traceability matrix (`state/traceability.md`) to find only the affected slices and tasks, bump the baseline to `baseline/vN+1`, and get approval per the change's class.
