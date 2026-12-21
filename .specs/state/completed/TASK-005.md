---
task: TASK-005
session: gm-20261218-132000
completed_at: 2026-12-22T09:38:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-005
- **Files created:** `scripts/demos/demo_s000.ps1`
- **Files modified (within scope):** none
- **Files modified outside scope:** NONE (`specs.sh scope TASK-005 main` → `scope OK`)
- **Tests seen failing first:** Script designed with `$ErrorActionPreference = 'Stop'` and explicit `$LASTEXITCODE` assertions failing on any non-zero sub-check or missing JSON device array / `config.toml`.
- **Commands run:**
  - `bash .specs/tools/specs.sh scope TASK-005 main` → `scope OK`
  - `pwsh -NoProfile -File scripts/demos/demo_s000.ps1` → exit 0 (`specs.sh check --strict`, `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace`, and `noisex-cli devices --json` returning 4 endpoints with 2 Virtual Audio Cables and seeded `config.toml` verified)
- **Rules & invariants:** `NFR-012` quality gates and `S-000` walking-skeleton vertical round-trip verified end-to-end.
- **Acceptance criteria:**
  - [x] AC-1: `demo_s000.ps1` exits `0` on integrated `main`, closing Milestone M0 (`S-000`).
- **Demo:** `pwsh -NoProfile -File scripts/demos/demo_s000.ps1` → `=== Slice S-000 Walking Skeleton Demo PASSED ===`
- **Assumptions & limitations:** none
- **Spec impact:** none
