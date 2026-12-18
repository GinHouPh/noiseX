---
tier: agents
role: cross-agent-communication-standard
read: when formatting or parsing messages
updated: 2026-12-15
---

# Cross-Agent Communication Standard

> AI instruction: All inter-agent communication is persisted in your own append-only stream `.specs/coordination/messages/{session_id}.messages.md`. Every entry uses the envelope below. Never edit past entries and never write to another agent's stream.
> Messages are not a chat. Write one only when another agent or a human needs to act on, or later audit, what you say.

---

## 1. Envelope

```markdown
---

## MSG-{sequence}: {MESSAGE_TYPE}
- **Timestamp:** {ISO 8601 UTC}
- **Task:** {TASK-NNN | none | general}
- **Priority:** info | action-required | urgent
- **Payload:**
  {structured description, evidence, proposal, or handoff details}
```

Sequence numbers are per stream (`MSG-001`, `MSG-002`, …). Cite other messages as `{session_id}#MSG-NNN`.

---

## 2. Reading other agents' messages

Streams travel on agent branches until merged. To see everyone's open messages:

```bash
bash .specs/tools/specs.sh messages          # tail of each remote agent/* stream
```

Check for `action-required` and `urgent` messages that name your task or a contract you depend on at: session start, before each commit, and before opening a PR.

---

## 3. Execution messages

> **Template example:** The message examples below use placeholder task IDs (`TASK-NNN`, `TASK-MMM`, `TASK-PPP`). They are not plan content.

### 3.1 `SESSION_STARTED`
After onboarding.
```markdown
## MSG-001: SESSION_STARTED
- **Timestamp:** 2026-12-01T09:05:25Z
- **Task:** none
- **Priority:** info
- **Payload:**
  Role: builder. Branch `agent/cc-20261201-090500`. Read `_index.md`, `protocol.md`, `current_state.md`. Capabilities: backend, database, testing.
```

### 3.2 `TASK_CLAIMED`
Immediately after the claim push is accepted.
```markdown
## MSG-002: TASK_CLAIMED
- **Timestamp:** 2026-12-01T09:12:00Z
- **Task:** TASK-NNN
- **Priority:** action-required
- **Payload:**
  Claim branch `claim/TASK-NNN` created. Dependencies done on main: TASK-MMM, TASK-PPP. Lease until 2026-12-01T13:12:00Z.
```

### 3.3 `CLAIM_COLLISION_RESOLVED`
Your claim push was rejected.
- Payload: `TASK-NNN already claimed by {session}. Selected TASK-MMM instead.`

### 3.4 `PROGRESS_UPDATE`
At milestones inside a task (not every commit).
- Payload: what is done, what is next, and anything the reviewer should know.

### 3.5 `SESSION_HEARTBEAT`
At least every 60 minutes on long tasks (and push your branch).
- Payload: `Still on TASK-NNN. State: {one line}. Next: {one line}.`

### 3.6 `TASK_BLOCKED`
- Payload: `Blocked by {factor}. Tried: {what}. Need: {what, from whom}. Meanwhile: {other task or idle}.`

### 3.7 `HANDOFF` / `TASK_RELEASED`
Transferring or abandoning an incomplete task. Payload must contain: **Work completed · Remaining · Branch · Next step**, and the claim must be released (`protocol.md` §3.6).

### 3.8 `TASK_RECLAIM_ANNOUNCED`
Before deleting a stale claim. Payload: the three stale conditions with their timestamps.

### 3.9 `TASK_COMPLETED`
Payload: summary, PR link, evidence file path `.specs/state/completed/TASK-NNN.md`, and the test result line.

### 3.10 `REVIEW_REQUEST` / `REVIEW_RESULT`
```markdown
## MSG-008: REVIEW_RESULT
- **Task:** TASK-NNN
- **Priority:** info
- **Payload:**
  **Result:** APPROVED | APPROVED_WITH_CONCERNS | REVISION_REQUIRED | REJECTED
  **Reviewer:** cx-20261201-091000
  **Scope check:** clean (`specs.sh scope TASK-NNN`)
  **Findings:** {numbered, each with file and line}
```

### 3.11 `SESSION_COMPLETED`
Payload: tasks finished, tasks released, anything the next session must know.

---

## 4. Contract and change messages

### 4.1 `CONTRACT_CHANGE_PROPOSED`
Also add an entry to `state/change_requests.md`.
```markdown
## MSG-004: CONTRACT_CHANGE_PROPOSED
- **Task:** TASK-NNN
- **Priority:** urgent
- **Payload:**
  **Change:** return the refresh token in an HttpOnly cookie instead of the JSON body.
  **Why:** the security model forbids token storage in script-readable storage.
  **Affected files:** `contracts/api_contracts.md#auth`.
  **Impacted tasks:** TASK-MMM (login UI), TASK-PPP (auth tests).
  **Decision needed from:** architect
  **Recommended:** approve.
  **If no reply:** pause only the refresh-token path; continue other work.
```

### 4.2 `CONTRACT_CHANGE_APPLIED`
Sent by the architect when an approved change has merged. Impacted tasks must pull and rebase.

### 4.3 `ASSUMPTION_RAISED`
Build mode only, when a spec is ambiguous but not blocking. Payload: the assumption, the spec reference, confidence, how to undo it. Also append to `foundation/assumptions.md` via your PR.

---

## 5. Planning and gate messages (Plan mode)

| Type | Sender | Payload must contain |
|---|---|---|
| `GATE_REQUEST` | orchestrator | Gate (G1–G4), decision summary link, decisions needed each with a recommended default, what happens on no reply |
| `GATE_DECISION` | human or delegated approver | Gate, decision per item, conditions, new baseline version if G3 |
| `CRITIC_FINDINGS` | critic | Artifact reviewed, numbered defects with references, severity, outcome: `approved` / `needs_revision` / `needs_human_decision`, revision cycle number (max 2) |
| `SPIKE_RESULT` | architect or builder | Spike ID, pass criteria, measured result, outcome (confirmed / adjust design / pivot), ADRs affected |
| `PLAN_REVISED` | planner | What changed, which tasks/slices were regenerated, new plan version |
| `ESCALATION` | any | What stopped you (budget, repeated failure, irreversible action, missing permission), what you tried, options with a recommendation |

---

## 6. Message hygiene

- One topic per message. Keep payloads short and structured; link to files instead of pasting them.
- Never put secrets, tokens or personal data in a message.
- A message that requires an answer names who must answer and by when, and states the default.
