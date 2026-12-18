---
tier: agents
role: human-gates-autonomy-and-question-format
read: Plan mode at every gate; any time you consider asking the human something
updated: 2026-12-15
---

# Human Gates, Autonomy & Questions

> AI instruction: The human is the decision authority, not a bottleneck. Ask only at the gates below or when a rule in §4 requires it. Everything else is auto-approved if the validators pass. Each ask uses the question format in §3, with a recommended default.

---

## 1. The four gates

| Gate | After | Human decides | Auto-pass condition |
|---|---|---|---|
| **G1 Scope** | P2 | MVP list, non-goals, success metrics | At A3: default (approve) applies after the wait time |
| **G2 Architecture** | P4 | Stack, data model and tenancy approach, hosting and cost, security posture (only the costly or irreversible items) | None for those items; the rest auto-passes if validators and critic pass |
| **G3 Baseline** | P7 | Plan, budget, risks, milestones; tags `baseline/vN` | Never (the human tags the baseline) |
| **G4 Release** | Build mode complete | Ship or not, based on the goal scorecard | Never |

Each gate presents a **decision summary**, not the full artifacts, using this template:

```text
Gate: G1..G4    Project: <name>    Baseline: <version>
Decisions needed: <numbered; each with options and a recommendation>
What changed since the last gate: <3 lines>
Top risks: <3 items with mitigation>
Budget: <used / planned>    Schedule range: <low to high, with confidence>
Evidence: <links to validator and critic reports>
If approved: <what starts next>
```

Send it as a `GATE_REQUEST`; record the answer as a `GATE_DECISION` and in `state/decisions_log.md`.

## 2. Autonomy levels

Set in `foundation/brief.md` (default **A2**); the human may change it at any time.

| Level | Behavior |
|---|---|
| **A1 Guided** | Confirms with the human at the end of every planning phase and before each milestone |
| **A2 Gated (default)** | Confirms only at G1–G4 and on the always-ask list (§4) |
| **A3 Autonomous** | Confirms only at G3 (baseline) and G4 (release). Stops on any irreversible, out-of-budget or restricted action. Defaults apply after the wait time |

## 3. Question format

Every question to the human has the same shape. Batch questions; at most five at a time; keep working on unblocked lanes while waiting.

```text
Question: <the decision>
Why it matters: <effect on scope, cost, risk or architecture>
Options: A <...> | B <...> | C <...>
Recommended: <option and one-line reason>
If wrong: <cost of correcting later>
If no reply: <what the agent will assume or do>
Wait time: <how long before the default applies, at A3 only>
```

## 4. Always ask / never ask

**Always ask:**
- Scope changes after G1; irreversible or costly architecture choices.
- Spending above the budget or any paid service not in the plan.
- Production deployment; deleting data; real credentials or real user data.
- Legal, financial or safety-critical choices.
- Production-affecting actions of any kind at every autonomy level.

**Never ask:** naming, formatting, routine library choices inside the approved stack, or anything a validator or a spec already decides.

## 5. Permission classes (enforce by habit, and by tooling where available)

| Class | Examples | Rule |
|---|---|---|
| Free | Read files, write inside your scope, run tests, install dev dependencies already approved | Allowed |
| Guarded | Calls to new external hosts, new paid services, migrations against shared data, force-pushes to `main` | Allowed only if in the approved plan; otherwise ask |
| Restricted | Production deploy, deleting data, real credentials, spending money, publishing | Always ask the human |

## 6. Human controls available at any time

Pause the pipeline; change autonomy level; change priorities; override a decision (this creates a change request); inspect any spec and its git history; roll back to any `baseline/vN` tag.

## 7. Absence handling

If the human does not answer: follow the recommended default for **reversible** decisions and record each as an assumption; keep every irreversible or restricted item parked; summarize all defaults taken when the human returns.

---

## Light profile note

The Light profile skips Gate G2. The architect still records options and ADRs in P4, and the architecture decisions (stack, hosting, cost, anything irreversible) are presented inside the G3 baseline summary for approval. Light projects therefore have three gates: G1, G3, G4.
