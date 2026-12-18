---
tier: agents
role: task-execution-guide
read: during Phase 3 (implementation)
updated: 2026-12-15
---

# Bounded Task Execution Guide

> AI instruction: This guide governs how you write code once a task is claimed. It is stack-agnostic on purpose. Language, framework, naming and formatting rules live in `implementation/coding_standards.md`, `implementation/backend_guide.md` and `implementation/frontend_guide.md`; commands live in `implementation/infrastructure.md`.

---

## 1. Scope boundary invariants

Each task in `execution/tasks.md` carries:

```markdown
**Scope boundary:**
- **INCLUDED:** `path/or/glob`, `path/or/glob`
- **EXCLUDED:** `path/or/glob`
```

1. **Zero out-of-scope writes.** Create, modify or delete only files matching `INCLUDED`.
2. **Read-only context.** `EXCLUDED` files may be read (types, shared utilities, contracts) but never edited.
3. **Specs are immutable during coding.** Do not edit `.specs/` except your own message stream, session file, and your task's evidence file. Spec changes go through a change request.
4. **Verify before every commit.** Run `bash .specs/tools/specs.sh scope TASK-NNN`. If a file is out of scope, restore it:
   ```bash
   git checkout origin/main -- path/to/unauthorized/file
   ```
5. **Need a file you do not own?** Do not edit it. Emit `TASK_BLOCKED` or propose a scope change; the planner adjusts the task.

## 2. Tests first

- Write the tests named in `Tests first` before the implementation. Run them and confirm they fail for the expected reason. Commit them before implementation commits.
- Tests must trace to a user story acceptance criterion, a domain rule, or a contract (see `implementation/testing_strategy.md`). Do not add untraceable tests.
- Never delete, skip, loosen or rewrite a test to make it pass.

## 3. Follow the specified architecture

- Respect module boundaries and allowed dependencies in `architecture/module_map.md`.
- Follow the layering, error-handling and logging rules in `implementation/backend_guide.md` / `frontend_guide.md`.
- Do not introduce a component, pattern, integration or technology that is not in `architecture/system_design.md`. Record a proposal first.

## 4. Dependency and configuration guardrails

- **No unauthorized dependencies.** Use packages already declared. If you need a new one, document the need (name, license, why no existing option works) in a change request and wait for approval.
- **No undeclared configuration.** Every environment variable and setting must exist in the schema in `implementation/infrastructure.md`. Access configuration only through the project's validated configuration module, never directly in business logic.
- **No secrets** in code, tests, logs or messages.

## 5. Budgets and stopping

The task's `Budget` bounds you: `max_iterations` for the verify-fix loop and `escalate_if` conditions (for example, any contract change, any new dependency). When a bound is reached, stop and emit `ESCALATION` (`agents/conflict_resolution.md` §5, §9).

## 6. Commits

- Small, focused commits. Message format `type(scope): summary — TASK-NNN` (conventions in `implementation/coding_standards.md`).
- Tests-first commit, then implementation commits, then evidence commit.
- Push regularly; a push is your heartbeat.
