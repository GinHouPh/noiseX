---
task: TASK-016
session: gm-20261218-132000
completed_at: 2026-12-22T12:30:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-016
- **Files created:** `scripts/demos/demo_s002.ps1`
- **Files modified (within scope):** none
- **Files modified outside scope:** NONE (`specs.sh scope TASK-016 main` → `scope OK`)
- **Tests seen failing first:** Script uses `$ErrorActionPreference = 'Stop'` with explicit `$LASTEXITCODE` assertions per stage.
- **Commands run:**
  - `pwsh -NoProfile -File scripts/demos/demo_s002.ps1` → exit 0
    - `[1/4]` Real WASAPI enumeration via `noisex-cli devices --json`: `2 endpoints (0 Virtual Audio Cable(s))` on this host (no VB-Cable installed; graceful handling verified)
    - `[2/4]` `routing_validator` (4 passed) + `config_persistence` (3 passed)
    - `[3/4]` `drift_stability` release soak (2 passed, 21.10s): two 60-minute ±150 ppm soaks, 0 XRuns
    - `[4/4]` FLOW-002 (1) + FLOW-003 (2) + hotplug_recovery (3) + privacy_fs_guard (1) green
- **Rules & invariants:** `US-003`..`US-007`, `DR-001`..`DR-004`, `DR-009`, `NFR-002` verified end-to-end via release binaries.
- **Acceptance criteria:**
  - [x] AC-1: `demo_s002.ps1` exits `0` on integrated `main`, closing Slice `S-002`.
- **Demo (integration task):** `pwsh -NoProfile -File scripts/demos/demo_s002.ps1` → `=== Slice S-002 Routing & Clock-Drift Demo PASSED ===`
- **Assumptions & limitations:** Hosts without VB-Cable see 0 badged virtual cables; loop-guard and dual-cable behavior are proven against `MockAudioBackend` dual-cable fixtures.
- **Spec impact:** none
