---
tier: coordination
role: multi-agent-collaboration-protocol
read: mandatory before claiming or executing any task
updated: 2026-12-15
---

# Multi-Agent Coordination Protocol

> AI instruction: These are the non-negotiable rules of engagement for every agent working on this project.
> No agent may write or edit source code without an active, confirmed task claim secured through this protocol.
> Violation of scope boundaries or silent contract changes is rejected at peer review and CI.

**Design principle:** coordination state lives in **git itself** (refs, branches, merged files), never in one shared mutable file. Each agent writes only files that no other agent writes. This removes merge conflicts on coordination files and makes claims genuinely atomic.

---

## 1. Identity & Session Conventions

### 1.1 Platform identity vs. session identity
- **Platform identity:** the runtime executing the code (e.g. `codex`, `claude-code`, `cursor`, `windsurf`, `gemini-cli`, `copilot`, `antigravity`).
- **Session identity (`session_id`):** a unique string generated at startup for this execution instance.

```
{platform_short}-{YYYYMMDD}-{HHMMSS}        e.g. cc-20261201-090500
```

| Prefix | Platform |
|---|---|
| `cx` | OpenAI Codex CLI / Desktop |
| `cc` | Claude Code |
| `cr` | Cursor |
| `ws` | Windsurf / Cascade |
| `gm` | Gemini CLI / Jules |
| `cp` | GitHub Copilot coding agent |
| `ag` | Google Antigravity |
| `xx` | Generic / custom agent |

### 1.2 Role
Each session declares one **role** (see `agents/roles.md`): `orchestrator`, `analyst`, `architect`, `builder`, `reviewer`, `critic`, `verifier`, `integrator`. Role decides which paths a session may write. A session may change role only by registering a new session.

---

## 2. Workspace Isolation: Git Worktrees

1. Every session creates its own worktree on its own branch:
   ```bash
   git fetch origin main
   git worktree add -b agent/{session_id} ../wt-{session_id} origin/main
   ```
2. All edits, commands and test runs happen inside `../wt-{session_id}`.
3. `main` is protected: it changes only through reviewed Pull Requests merged by the **integrator** (§7).

---

## 3. Task Claiming & Lease Protocol (atomic)

### 3.1 Why a claim branch
Two agents who each push to their *own* branch never collide, so they would not find out that both claimed the same task. A claim must therefore be a push that **only one agent can win**. System2specs uses a **claim branch**: `claim/TASK-NNN`. A git remote refuses to create a branch that already exists with different history, so the second pusher is rejected. No database or server is needed.

**A task is claimed if and only if the ref `origin/claim/TASK-NNN` exists.**

### 3.2 Eligibility check
Before claiming, verify all of:
- No `origin/claim/TASK-NNN` ref exists (`git ls-remote --heads origin 'claim/*'`).
- Every task in `Depends on` is **done on `main`**: the file `.specs/state/completed/TASK-XXX.md` exists on `origin/main`.
- The task's `Required capabilities` match your declared capabilities.
- The task's `Execution mode` is `ai_executable` or `ai_assisted` (never `human_required` or `external`).
- Its `INCLUDED` paths do not overlap the `INCLUDED` paths of any currently claimed task.
- The task belongs to the active milestone (`execution/milestones.md`).

### 3.3 Claim procedure
Run `bash .specs/tools/specs.sh claim TASK-NNN {session_id}`, or do it by hand:

1. Build a claim commit on top of `origin/main` that adds `.specs/coordination/claims/TASK-NNN.claim.md`:
   ```
   task: TASK-NNN
   session: {session_id}
   claimed_at: {UTC ISO timestamp}
   lease_expires: {UTC ISO timestamp, +4 hours}
   branch: agent/{session_id}
   ```
2. Push it as the claim branch (no force):
   ```bash
   git push origin {claim_commit}:refs/heads/claim/TASK-NNN
   ```
3. **Push accepted → you own the task.** Emit `TASK_CLAIMED` in your message stream.
4. **Push rejected → someone else owns it.** Do nothing else with that task. Pick another eligible task and emit `CLAIM_COLLISION_RESOLVED`.

The claim file lives only on the claim branch. It is never merged into `main`.

### 3.4 Lease and heartbeat
- **Lease:** 4 hours from `claimed_at`.
- **Heartbeat = a push to your `agent/{session_id}` branch.** Any commit counts. On long tasks push at least every 60 minutes and emit `SESSION_HEARTBEAT`. Pushing also extends your lease: re-run `specs.sh renew TASK-NNN` or update `lease_expires` in the claim file with a new commit on the claim branch (fast-forward, so only the owner may do it).
- **Stale claim:** a claim is stale only when **all three** hold: `lease_expires` has passed; the claimant's `agent/*` branch has no push within the lease; no open Pull Request exists from it.

### 3.5 Reclaiming a stale claim
1. Confirm all three stale conditions.
2. Emit `TASK_RECLAIM_ANNOUNCED` in your stream.
3. Delete the stale ref: `git push origin --delete claim/TASK-NNN`. If it is already gone, another agent got there first — continue to step 4 and let the push decide.
4. Run the normal claim procedure (§3.3). Only one reclaimer can win.
5. Mention the reclaim in your first commit message so the previous work can be salvaged from the old agent branch.

### 3.6 Release
- **On completion:** the integrator deletes `claim/TASK-NNN` after the PR merges.
- **On abandon or handoff:** `git push origin --delete claim/TASK-NNN`, then emit `HANDOFF` or `TASK_RELEASED`.

---

## 4. Scope Boundary Enforcement

Every task defines:
- **`Scope boundary: INCLUDED`** — the exact files and directories the agent may create or edit.
- **`Scope boundary: EXCLUDED`** — files the agent must never modify directly (shared configs, schemas, contracts, specs).

**Implicit allowed paths** (always allowed, listed so they are never confused with scope violations):
- `.specs/coordination/messages/{session_id}.messages.md`
- `.specs/coordination/sessions/{session_id}.md`
- `.specs/state/completed/TASK-NNN.md` (the task's own evidence file)

> **Enforcement:** run `bash .specs/tools/specs.sh scope TASK-NNN` before every commit and in CI. A PR touching any other file fails review with `REVISION_REQUIRED`.

**Parallel-safety rule:** two tasks whose `INCLUDED` paths overlap must be ordered with `Depends on`. The planner guarantees this; the claim check enforces it.

---

## 5. Contract Change Protocol

A **contract** is any approved shared specification: `architecture/data_model.md`, `contracts/*`, `architecture/security_model.md`, `architecture/module_map.md`, and ADRs.

If implementing a task requires changing a contract:
1. **Never edit the contract silently.**
2. Emit `CONTRACT_CHANGE_PROPOSED` and add an entry to `state/change_requests.md` with the exact change, justification and impact (affected tasks, requirements, tests).
3. Pause only the affected interface. Continue unaffected work.
4. The **architect** (or the human, for Gate G2 decisions — see `agents/human_gates.md`) approves or rejects. Approval is a PR that edits the contract and regenerates dependents per `_index.md` regeneration rules.
5. Affected in-flight tasks get a `CONTRACT_CHANGE_APPLIED` message and must rebase (`agents/conflict_resolution.md` §4).

---

## 6. Communication & Logging

- Agents communicate through **append-only message streams**: `.specs/coordination/messages/{session_id}.messages.md`.
- Each agent writes **only its own** stream. Never edit another agent's file.
- Streams travel on the agent's branch. To read other agents' streams before they merge, fetch their branches: `bash .specs/tools/specs.sh messages`.
- Message schemas: `agents/communication.md`.

---

## 7. Merge Authority

| Change | Who merges |
|---|---|
| Task PR (code, tests, evidence file) | **Integrator**: requires reviewer `APPROVED` (or `APPROVED_WITH_CONCERNS`), green CI, clean scope check |
| Spec or contract change | Integrator, after architect approval (human approval for gate decisions) |
| Planning artifacts (Plan mode) | Integrator, after the relevant gate decision |
| Baseline tag `baseline/vN` | Human only |

The integrator is the human by default. At autonomy level A3 (`agents/human_gates.md`) a designated integrator session may merge when every condition above is met. The integrator never reviews work it authored.

A task becomes `done` when its evidence file `.specs/state/completed/TASK-NNN.md` is on `main`.

---

## 8. Shared Files (read-mostly)

| File | Written by | When |
|---|---|---|
| `execution/tasks.md` | planner (via change request) | Plan mode and replans |
| `coordination/task_board.md` | integrator or `specs.sh status` | Snapshot only; never the source of truth |
| `state/decisions_log.md` | any agent, append-only, one entry per PR | New ADRs |
| `state/known_issues.md` | any agent, append-only | New issues |

Append-only files that several agents touch can still conflict on the last line. Resolve by keeping both entries in order (`agents/conflict_resolution.md` §3).
