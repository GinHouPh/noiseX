---
tier: agents
role: agent-onboarding-runbook
read: first action of any new agent session (Build mode); Plan mode sessions use steps 1–4
updated: 2026-12-15
---

# Agent Onboarding Runbook

> AI instruction: Follow this checklist whenever you start a session. Do not inspect or edit code until Step 5 is done.

---

## Step 1: Establish your session identity and role

```text
{platform_prefix}-{YYYYMMDD}-{HHMMSS}        e.g. cc-20261201-090500
```
Prefixes: `cx` Codex · `cc` Claude Code · `cr` Cursor · `ws` Windsurf · `gm` Gemini CLI · `cp` Copilot · `ag` Antigravity · `xx` other.
Pick one role from `agents/roles.md`. If the user did not assign one, you are a `builder` in Build mode or the `orchestrator` in Plan mode.

## Step 2: Create your isolated worktree

Never work in the root checkout or on `main`.
```bash
git fetch origin main
git worktree add -b agent/{session_id} ../wt-{session_id} origin/main
cd ../wt-{session_id}
```
Then run the **install** command from `implementation/infrastructure.md` → "Project commands". If that section is still a template, you are in Plan mode; skip installing.

## Step 3: Register your session

Create `.specs/coordination/sessions/{session_id}.md` using the format in `coordination/agent_registry.md`. Commit and push to `agent/{session_id}`. Do not edit any shared table.

## Step 4: Open your message stream

Create `.specs/coordination/messages/{session_id}.messages.md`:
```markdown
# Session Message Log: {session_id}
- **Platform:** {name}
- **Role:** {role}
- **Started at:** {UTC}

---

## MSG-001: SESSION_STARTED
- **Timestamp:** {UTC}
- **Task:** none
- **Priority:** info
- **Payload:**
  Role {role}. Branch `agent/{session_id}`. Read `_index.md`, `protocol.md`, `current_state.md`.
```

## Step 5: Acquire context

1. Read `.specs/state/current_state.md`: phase, active milestone, open gates.
2. Read `.specs/state/decisions_log.md` (scan) and `.specs/state/known_issues.md` for your area.
3. Run `bash .specs/tools/specs.sh messages` and read any `action-required` or `urgent` message that mentions your area.
4. **Plan mode:** continue at `agents/planning_pipeline.md`.
   **Build mode:** run `bash .specs/tools/specs.sh next`, choose a task matching your capabilities, then continue at `agents/lifecycle.md` Phase 2.
