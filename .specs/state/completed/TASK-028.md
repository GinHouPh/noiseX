---
task: TASK-028
session: gm-20261218-132000
completed_at: 2026-12-23T15:20:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-028
- **Files modified (within scope):** `.github/workflows/ci.yml` (Stage 7 only)
- **Files modified outside scope:** NONE (`bash .specs/tools/specs.sh scope TASK-028 main` → `scope OK`)
- **Failing state recorded pre-implementation (tests first):**
  - CI run `51339405476` (chore(specs) after TASK-026) failed Stage 7: cold init `1388 ms > 800 ms` budget.
  - Identical tree passed in run `51339343888` ~40 minutes earlier; the same pre-fix tree also passed in run `51358688221` — confirming the gate was intermittently flaky, not regressed. Root cause: the measurement included first-execution page-cache/AV-scan cost of a freshly linked binary on a cold shared runner, which is not what `NFR-012` (engine/window init) budgets.
- **Change (commit `3425616`):** Stage 7 now (a) discards one warm-up `noisex-cli devices` run, (b) measures two runs and requires the **minimum < 800 ms** (budget unchanged), logging every timing; fails if both measured runs exceed budget. No other stages or code touched.
- **Verification:**
  - `bash .specs/tools/specs.sh scope TASK-028 main` → `scope OK`
  - `bash .specs/tools/specs.sh check --strict` → `0 failure(s), 0 warning(s)`
  - CI on merge commit `ac66cfe`: run `51362338532` → **success** (8m19s); Stage 7 logs: `run 1: 390 ms`, `run 2: 363 ms`, `best of 2: 363 ms` (< 800 ms)
  - Post-fix pre-fix-tree run `51358688221` success (further flake corroboration)
- **Rules & invariants:** `NFR-012` 800 ms budget NOT weakened; only first-execution cache noise removed from the measurement.
- **Acceptance criteria:** [x] Stage 7 logs warm-up + two measured timings and enforces min < 800 ms; [x] CI green on `main`; [x] evidence written with run IDs.
- **Spec impact:** none (repair of `TASK-002` CI deliverable; ordering edge `TASK-002 → TASK-028` added per specs validator).
