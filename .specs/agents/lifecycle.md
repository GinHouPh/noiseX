---
tier: agents
role: agent-lifecycle-runbook
read: during every stage of Build-mode execution
updated: 2026-12-15
---

# Agent Session Lifecycle (Build Mode)

> AI instruction: Execute the six phases in order. Never skip a phase or mark a task done without passing the verification gates. This lifecycle is the execution loop for **one task**; the project-level pipeline that surrounds it is described in `agents/planning_pipeline.md` (before) and `operations/release_plan.md` (after).
> "Run the X command" always means the command defined in `implementation/infrastructure.md` → "Project commands".

---

## Overview

```
Phase 1: Bootstrap & Orient ─► Phase 2: Select & Claim ─► Phase 3: Tests First & Implement
          ▲                                                           │
          │ (recover / rebase)                                        ▼
Phase 6: Exit or Next Task ◄─ Phase 5: Evidence & Handoff ◄─ Phase 4: Verify & Audit
```

---

## Phase 1: Bootstrap & Orient
1. Run `agents/onboarding.md` (session id, worktree, session file, message stream).
2. Read `_index.md`, `coordination/protocol.md`, `state/current_state.md`.
3. Scan `state/decisions_log.md` for ADRs that constrain your area.

## Phase 2: Select & Claim
1. `bash .specs/tools/specs.sh next` lists tasks that are unblocked and unclaimed.
2. Choose one that matches your capabilities and `Execution mode` (`ai_executable` or `ai_assisted`).
3. Claim it atomically: `bash .specs/tools/specs.sh claim TASK-NNN {session_id}` (see `protocol.md` §3).
4. If the push is rejected, pick another task and emit `CLAIM_COLLISION_RESOLVED`.
5. Emit `TASK_CLAIMED`.

## Phase 3: Tests First, Then Implement
1. Read the task's **context pack**: only the files and sections listed under `Spec refs`.
2. Write a short plan (kept in your session context; not committed).
3. **Tests first:** write or complete the tests named in the task's `Tests first` field. Run them and confirm they **fail for the right reason**. Commit them separately.
4. Implement strictly within `Scope boundary: INCLUDED`. Never edit `EXCLUDED` files.
5. If a contract must change, stop that interface and follow `protocol.md` §5.
6. Obey the task `Budget`: stop when `max_iterations` is reached or an `escalate_if` condition occurs; emit `ESCALATION`.
7. Push your branch at least hourly (heartbeat) and post `PROGRESS_UPDATE` at milestones.

## Phase 4: Verify & Audit
1. Run, in order: **lint**, **typecheck**, **test** (full suite, then the task's targeted tests), and **e2e** if the task defines an end-to-end target.
2. Check every acceptance criterion (US-NNN AC) mapped to the task, and every domain rule (DR-NNN) it governs.
3. Run `bash .specs/tools/specs.sh scope TASK-NNN`. It must report zero out-of-scope files.
4. Fix failures iteratively within your budget. Never weaken a test.

## Phase 5: Evidence & Handoff
1. Write `.specs/state/completed/TASK-NNN.md` using the Completion Evidence format in `agents/verification.md`.
2. Open a Pull Request titled `TASK-NNN: {title}`; paste the evidence in the description.
3. Set `Review required` handling: request review with `REVIEW_REQUEST` if the task requires it.
4. Emit `TASK_COMPLETED`. Do **not** edit `task_board.md` or `current_state.md`.
5. After the reviewer approves, the integrator merges; the task is `done` once the evidence file is on `main`.

## Phase 6: Exit or Next Task
- **Next task:** pull latest `main` into your worktree and return to Phase 2.
- **Ending the session:** set `status: completed` in your session file, emit `SESSION_COMPLETED`, release any claim you will not finish (`HANDOFF`), then:
  ```bash
  cd .. && git worktree remove ../wt-{session_id}
  ```
- **Recovering from a crash or conflict:** `agents/conflict_resolution.md`.

---

## Slice completion (when the last task of a slice merges)

The slice's **integration task** runs the slice demo script and records the result in the evidence file (`demo:` field). A slice is complete only when its demo passes against the integrated `main`. See `execution/milestones.md`.
