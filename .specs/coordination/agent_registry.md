---
tier: coordination
role: agent-session-registry
read: start and end of every session
updated: 2026-12-15
---

# Agent Session Registry

> AI instruction: Every session registers by creating **its own file** `.specs/coordination/sessions/{session_id}.md`. Never edit another session's file and never add rows to a shared table — shared tables are the main source of merge conflicts in multi-agent work.

---

## Session file format

```markdown
---
session_id: cc-20261201-090500
platform: Claude Code
role: builder                      # orchestrator | analyst | architect | builder | reviewer | critic | verifier | integrator
capabilities: [backend, database, testing]
branch: agent/cc-20261201-090500
status: active                     # active | idle | completed | abandoned
started_at: 2026-12-01T09:05:00Z
current_task: TASK-NNN             # or none
---
```

Update `status` and `current_task` only in your own file, and push the update to your branch. The last push to your `agent/*` branch is your heartbeat.

## Status definitions

- `active` — computing, editing or running tests.
- `idle` — initialized, or waiting on review or a contract decision.
- `completed` — finished all claimed work, submitted PRs, exited cleanly.
- `abandoned` — lease expired with no pushes and no open PR (set by whoever reclaims the task; see `protocol.md` §3.5).

## Listing sessions

```bash
git fetch origin 'refs/heads/agent/*:refs/remotes/origin/agent/*'
git for-each-ref refs/remotes/origin/agent --format='%(refname:short) %(committerdate:iso8601)'
```

Session files are pruned from `main` when the session's work has merged (the integrator deletes them in the merge commit or a periodic cleanup commit).
