---
tier: agents
role: verification-and-review-standard
read: during Phase 4 and Phase 5 of the lifecycle, and by every reviewer
updated: 2026-12-15
---

# Evidence-Based Verification & Peer Review Standard

> AI instruction: Never mark a task `review` or `done` without deterministic proof. Statements such as "implemented successfully" or "tests pass" without command output and file lists are treated as **unverified**.
> Commands below are named, not hardcoded. Take each from `implementation/infrastructure.md` → "Project commands".

---

## 1. Definition of Done (per task)

A task is done only when **all** hold:
- [ ] Tests listed in `Tests first` exist, were seen failing before the implementation, and now pass.
- [ ] `lint`, `typecheck` and the full `test` command pass.
- [ ] Coverage is not lower than before and meets `implementation/testing_strategy.md` targets.
- [ ] Every mapped acceptance criterion and domain rule is verified (cited in evidence).
- [ ] `specs.sh scope TASK-NNN` reports no out-of-scope files.
- [ ] No contract changed without an approved change request.
- [ ] No secrets, debug output or commented-out code left in production files.
- [ ] Documentation affected by the task is updated (inside the task's scope).
- [ ] The evidence file `.specs/state/completed/TASK-NNN.md` is complete.
- [ ] A reviewer returned `APPROVED` or `APPROVED_WITH_CONCERNS` (when `Review required: yes`).

## 2. Definition of Ready (before claiming)

A task is ready only when it has: governing requirement IDs, `Spec refs`, `Tests first`, `Scope boundary`, `Verification target`, `Execution mode`, a `Budget`, and all dependencies done. `specs.sh check` flags tasks that are not ready.

---

## 3. Completion Evidence file

Create `.specs/state/completed/TASK-NNN.md`:

```markdown
---
task: TASK-NNN
session: {session_id}
completed_at: {ISO UTC}
pr: {link or branch}
---

### Verification Evidence: TASK-NNN
- **Files created:** `path`, …
- **Files modified (within scope):** `path`, …
- **Files modified outside scope:** NONE (`specs.sh scope TASK-NNN` clean)
- **Tests seen failing first:** `path::name`, … (commit {sha})
- **Commands run:**
  - `{lint command}` → {result}
  - `{typecheck command}` → {result}
  - `{test command}` → {N passed, 0 failed}; branch coverage {XX.X}%
- **Rules & invariants:** `DR-001` verified by `file::test`; …
- **Acceptance criteria:**
  - [x] AC-1: {exact condition and where verified}
- **Demo (integration tasks only):** {script, result, evidence link}
- **Assumptions & limitations:** {list, or "none"}
- **Spec impact:** none | change request CR-NNN
```

The file's presence on `main` is what marks the task `done`.

---

## 4. Peer review checklist (reviewer sessions)

A reviewer never reviews its own work and never trusts the author's claims.

1. **Scope:** `git diff origin/main...agent/{claimant} --name-only` and `specs.sh scope TASK-NNN`. Any file outside `INCLUDED` (and the implicit allowed paths) → `REVISION_REQUIRED`.
2. **Independent execution:** check out the branch in your own worktree and run `lint`, `typecheck`, `test` yourself. Re-run the failing-first tests against the parent commit to confirm they failed.
3. **Contracts:** routes, schemas and UI contracts match `contracts/*` exactly; domain rules are enforced in the service layer, not only in controllers.
4. **Tests are honest:** no deleted, skipped or loosened tests; assertions test behavior, not implementation details; negative cases exist.
5. **Security:** no secrets, no PII in logs, permission checks match `architecture/security_model.md`.
6. **Traceability:** the evidence cites the right requirement IDs; the task's `Governs` is fully covered.
7. **Quality:** no duplicated logic that belongs in an existing module; no new dependency without an approved proposal.

### Outcomes
| Result | Meaning |
|---|---|
| `APPROVED` | Meets all criteria; ready for the integrator to merge. |
| `APPROVED_WITH_CONCERNS` | Non-blocking notes; merge, and log follow-ups in `state/known_issues.md`. |
| `REVISION_REQUIRED` | Defects or scope violations; author fixes and re-requests review. |
| `REJECTED` | Fundamental violation; task returns to `todo` and the claim is released. |

Post the result as `REVIEW_RESULT`. Limit: two `REVISION_REQUIRED` cycles per task; the third escalates to the architect or human.

---

## 5. Verifier checks (slice, milestone and release level)

The **verifier** role runs what a single task cannot: the slice demo against integrated `main`, end-to-end suites, load and accessibility checks from `domain/nfr.md`, security scans, migration forward/back tests. Results are stored as evidence files under `.specs/state/completed/` named `SLICE-NNN.md` / `MILESTONE-Mn.md` and referenced from the release scorecard (`operations/release_plan.md`).
