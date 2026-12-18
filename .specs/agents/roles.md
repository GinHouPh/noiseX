---
tier: agents
role: agent-roles-and-path-ownership
read: at onboarding (choose a role) and when deciding whether you may edit a path
updated: 2026-12-15
---

# Agent Roles & Path Ownership

> AI instruction: Roles are logical functions, not separate products. One model may play several roles over time, but **the author of an artifact never approves it**, and the critic must run in a separate session with its own context. A session holds one role at a time (declared in its session file). A role gives you write access only to the paths listed here.

---

## Roles

| Role | Mission | Phases | May write |
|---|---|---|---|
| **Orchestrator** | Runs the pipeline: stages, gates, budgets, routing, context packs, escalation. Produces no artifacts itself except state | Plan mode; state | `state/current_state.md`, `coordination/sessions/{own}`, own messages |
| **Analyst** | Triage, discovery, product definition, requirements | P0–P3 | `foundation/*`, `domain/*` |
| **Architect** | Architecture, ADRs, contracts, spikes, threat model; approves contract changes | P4, P5, change control | `architecture/*`, `contracts/*`, `implementation/*`, `state/decisions_log.md`, `execution/spikes.md` |
| **Planner** | Slicing, task contracts, DAG, milestones, estimates, replans | P6, change control | `execution/*` |
| **Builder** | Tests, implementation, local verification | P5 (skeleton), Build mode | Files in the claimed task's `INCLUDED` scope; own evidence file |
| **Reviewer** | Reviews diffs against task, contracts and standards; never reviews own work | Build mode | Own messages (`REVIEW_RESULT`); `state/known_issues.md` (append) |
| **Critic** | Independent whole-artifact review at gates; finds problems, does not fix them | P2, P4, P7, G4 | Own messages (`CRITIC_FINDINGS`) |
| **Verifier** | Slice, milestone and release verification: demos, end-to-end, load, security, accessibility | Build mode, release | `state/completed/SLICE-*.md`, `MILESTONE-*.md`; `operations/*` evidence |
| **Integrator** | Merges approved PRs, deletes claim refs, refreshes the board snapshot, prunes session files | Build mode | `coordination/task_board.md`, merges; the human by default |
| **Specialist** (on demand) | Security, data, UI/UX, infrastructure, domain expert; spawned for a bounded review or design task | P3–P5 | Own messages; the section they are assigned in a PR |

## Boundaries

1. **Only the planner edits the plan** (`execution/*`); only the architect edits contracts, ADRs and architecture; builders edit only files in scope.
2. **Separation of duties:** author ≠ reviewer ≠ integrator for any given PR. The critic is never the author of the artifact it critiques.
3. **No role edits another session's files.** Shared append-only files (`decisions_log.md`, `known_issues.md`, `change_requests.md`, `learning_log.md`) take one new entry per PR.
4. **The orchestrator moves state but does not create specs.**
5. **Humans hold decision authority** for scope, costly or irreversible choices, budget, production release and the baseline tag (`agents/human_gates.md`).
6. Every agent receives a **context pack** (the spec sections it needs), not the whole project history.

## Capabilities (for task matching)

Builders declare capabilities in their session file; tasks list `Required capabilities`. Standard values: `backend`, `frontend`, `database`, `testing`, `infrastructure`, `docs`, `security`, `mobile`, `ml`, `ui-design`. Add project-specific values to `foundation/glossary.md`.

## Model routing (optional, for cost and quality)

Use your strongest model for architecture, critic and hard-debugging work. Use smaller, faster models for boilerplate, formatting, test scaffolding and summaries. The critic should be a different model or at least a different prompt and fresh context from the author.
