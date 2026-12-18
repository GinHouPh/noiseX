---
tier: agents
role: conflict-resolution-and-recovery-guide
read: when encountering concurrency errors, merge conflicts, stale state, or failures
updated: 2026-12-15
---

# Conflict Resolution & Recovery Guide

> AI instruction: Use this runbook when an operation fails because of concurrency, stale claims, broken merges, crashes or repeated failures. Follow the algorithms exactly.
> "Run the X command" means the command in `implementation/infrastructure.md` → "Project commands".

---

## 1. Claim collision (push rejected)

**Symptom:** `git push origin {commit}:refs/heads/claim/TASK-NNN` is rejected, or `specs.sh claim` reports the claim exists.

1. You do **not** own the task. Do not edit anything for it.
2. Optionally read who owns it: `git fetch origin claim/TASK-NNN && git show FETCH_HEAD:.specs/coordination/claims/TASK-NNN.claim.md`.
3. Emit `CLAIM_COLLISION_RESOLVED` and run `specs.sh next` for another task.

## 2. Stale claim (crashed or silent agent)

**Symptom:** a claim exists, `lease_expires` has passed.

Reclaim only if **all three** are true: lease expired; the claimant's `agent/*` branch has no push within the lease; no open PR from it. Then follow `protocol.md` §3.5 (announce, delete claim ref, claim normally). Salvage useful work from the old branch by cherry-picking commits that fall inside your task's scope.

## 3. Merge conflicts

1. Never resolve by overwriting the remote file with your copy.
2. Rebase inside your worktree:
   ```bash
   git fetch origin main
   git rebase origin/main
   ```
3. For each conflicted file:
   - **Append-only logs** (`decisions_log.md`, `known_issues.md`, message streams): keep **both** entries in chronological order.
   - **Specs or contracts:** stop; this is a contract drift case (§4).
   - **Source code:** check the other change against your acceptance criteria before accepting it.
4. Run **lint**, **typecheck** and **test** again.
5. Continue the rebase and update your branch: `git push --force-with-lease origin agent/{session_id}` (your own branch only).

## 4. Contract drift (upstream spec changed while you work)

**Symptom:** a `CONTRACT_CHANGE_APPLIED` message names a contract your task uses, or `git diff HEAD origin/main -- .specs/` shows contract changes.

1. Pause the affected interface immediately.
2. Pull the latest `main` into your worktree (`git rebase origin/main`).
3. Re-read the changed contract section and the change request.
4. Adjust your code and tests to the new contract. If your task's scope no longer covers what must change, emit `TASK_BLOCKED` and ask the planner to adjust scope via a change request.
5. Re-run verification.

## 5. Repeated failure (same error three times)

1. Stop retrying the same approach. Write down in a message what you tried and the exact error.
2. Try **one** materially different approach (different hypothesis, smaller reproduction, read the dependency's source or docs).
3. If still failing, emit `ESCALATION` with options and a recommendation. Do not burn the remaining budget.

## 6. Flaky or wrong tests

- A test that fails intermittently: reproduce 5 times; if flaky, quarantine it with a tag, open `known_issues.md` entry with an owner and a deadline, and continue. Never silently ignore.
- A test that appears **wrong** (contradicts the spec): do not edit it to pass. Emit `TASK_BLOCKED` citing the requirement and the test; the analyst or architect decides.

## 7. Hallucinated API, package or file

Before using any library function, endpoint or file you did not see in this repository, verify it exists (read the dependency's types/docs, or compile a minimal usage). If it does not exist, do not fake it; adjust the approach or raise a proposal.

## 8. Context overflow or lost state

Rebuild context from files, not memory: `current_state.md`, your task definition in `execution/tasks.md`, your session file, your message stream, `git log` on your branch. Everything needed to resume is in git.

## 9. Budget or scope overrun

Stop new work. Emit `ESCALATION` with what is done, what remains, and options (cut scope, extend budget, split the task). Do not continue silently.

## 10. Planning-mode failures

See `agents/plan_validation.md` for validator and critic failures, and `agents/planning_pipeline.md` for returning to an earlier planning stage.
