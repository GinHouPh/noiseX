---
tier: agents
role: plan-validation-validators-critic-and-baseline
read: at the end of every planning phase and in P7
updated: 2026-12-15
---

# Plan Validation: Validators, Critic & Baseline

> AI instruction: Quality comes from layered checks, cheapest first. Run layer 1 after every artifact you create; run layer 2 at the gates. The author of an artifact never approves it. Plan validation is continuous, not a single end stage.

---

## 1. Layers

| Layer | Checker | When | What it catches |
|---|---|---|---|
| 1 Structural | `bash .specs/tools/specs.sh check` and the checklist in §2 | After every artifact | Missing files and references, orphan requirements, untested Musts, dependency cycles, path overlaps, tasks without done criteria |
| 2 Semantic | **Critic** (separate session, fresh context, different prompt, ideally different model) | At gates G1, G2, G3 and before release | Unrealistic estimates, hidden complexity, conflicts between requirements, missing security or operations work, scope creep |
| 3 Behavioral | **Verifier** | Build mode and release | Slice demos, end-to-end, load, accessibility, resilience |
| 4 Human | Project owner | At the four gates | Scope, costly/irreversible decisions, baseline, release |

## 2. Deterministic checklist (layer 1)

`specs.sh check` automates the items marked ⚙. The rest are manual for now.

| Area | Rule |
|---|---|
| ⚙ File map | Every file listed in `_index.md` exists |
| ⚙ References | Every `Spec refs` path in a task exists |
| ⚙ Task completeness | Every task has Governs, Spec refs, Depends on, Scope boundary, Verification target, Execution mode, Done when |
| ⚙ Dependency graph | No cycles; every dependency names an existing task |
| ⚙ Path overlaps | Tasks with identical `INCLUDED` patterns must be ordered by `Depends on` |
| ⚙ Story coverage | Every user story ID appears in some task's `Governs` |
| ⚙ Sizing | No task of complexity `XL` (decompose it) |
| ⚙ Evidence | Every `state/completed/TASK-NNN.md` matches an existing task |
| Sample markers | The sample blocks in `execution/tasks.md`, `state/decisions_log.md`, `execution/dependency_graph.md`, `execution/sprint_plan.md`, `contracts/api_contracts.md` and `contracts/ui_contracts.md` are deleted in P6, together with both `<!-- sample:start -->` and `<!-- sample:end -->` markers, and the sample row in `state/traceability.md` is replaced. No real task or ADR is written inside the markers: `specs.sh` ignores sample blocks only in `tasks.md` and `decisions_log.md`. Unbalanced markers in `tasks.md` or `decisions_log.md` are a ⚙ failure |
| ⚙ Coverage tables | In every spec file with a `coverage:start` table: required rows for the profile are not `todo` (`--strict`), `n/a` rows have a reason, `done` rows point to a non-empty section with no template placeholders |
| Requirement coverage | Every Must story has Given/When/Then criteria and at least one negative case |
| NFR measurability | Every NFR has a number and a measurement method |
| Contract coverage | Every entity, endpoint and screen has a matching contract entry |
| Security coverage | Permission matrix covers every role × endpoint; threat-model items map to requirements or tasks |
| Test coverage | Every slice has acceptance tests derived from its requirements |
| Slice shape | Every slice has an integration task and a demo task |
| Feasibility | Milestone 1 fits the capacity and budget; estimates carry confidence ranges |
| Scope | Nothing is planned that serves no capability or objective |

## 3. Ambiguity linter (P3)

Flag and fix: vague words (fast, easy, secure, flexible, intuitive, robust); missing numbers on non-functional requirements; stories without a negative case; conflicting rules between stories and domain rules; terms that are not in `foundation/glossary.md`; rules that depend on an undefined state.

## 4. Critic protocol

- Review with a **checklist** and a mandate to find defects, not to approve. List concrete defects with file and section references. General praise is not a finding.
- Send `CRITIC_FINDINGS` with: artifact, numbered defects, severity (blocking / major / minor), outcome, and revision cycle number.
- **Outcomes:** `approved` · `needs_revision` (name the owning phase and artifact) · `needs_human_decision` (a specific question with a recommended default).
- **Bounded:** at most **two revision cycles** per artifact per gate. A third failure escalates to the human as a decision, framed with both positions.
- A failed validation returns only the affected artifact to its owning phase. Never regenerate the whole plan.

### Critic checklist (P7 whole plan)
1. Does every objective trace down to tasks, and every task trace up to an objective?
2. Is anything planned that the MVP does not need?
3. Where is the hidden complexity (integrations, migrations, concurrency, permissions)? Is it spiked?
4. Are estimates realistic for the capacity, including review, testing and rework?
5. Are security, backup, observability and release work in the plan?
6. Do any two requirements, rules or ADRs conflict?
7. Which assumptions would break the plan if wrong? Are they low-confidence and scheduled for re-check?
8. Can a builder execute the first task from its contract alone, without inventing product decisions? (confirm with the dry run)

## 5. Baseline

On approval at Gate G3 the human tags the baseline (`git tag -a baseline/v1 -m "..."`) and sets `Phase: building`. A baseline is immutable: changes after it use `state/change_requests.md` and create `baseline/v2`, `v3`, … Record the validation report (validator output, critic findings, resolution) in the PR description or `state/learning_log.md`.
