---
task: TASK-010
session: gm-20261218-132000
completed_at: 2026-12-22T11:46:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-010
- **Files created:** `scripts/demos/demo_s001.ps1`
- **Files modified (within scope):** none
- **Files modified outside scope:** NONE (`specs.sh scope TASK-010 main` → `scope OK`)
- **Tests seen failing first:** Script asserts exit-code/`ConvertFrom-Json` failures and `noise_floor_reduction_db >= 18.0` per profile, failing fast on any sub-check regression.
- **Commands run:**
  - `pwsh -NoProfile -File scripts/demos/demo_s001.ps1` → exit 0
    - `[eco] frames=120000 noise_reduction=26.67 dB peak=-4.01 dBFS rtf=0.0311`
    - `[max] frames=120000 noise_reduction=36.74 dB peak=-5.37 dBFS rtf=0.0381`
    - `[eco] bench rtf=0.0160 (<= 0.05) latency=23 ms (<= 25 ms) passed=True`
    - `[max] bench rtf=0.0161 (<= 0.20) latency=33 ms (<= 35 ms) passed=True`
    - `realtime_no_alloc` (3 passed) + `snr_quality` (1 passed) + `noisex-cli` suites (6 passed)
- **Rules & invariants:** `NFR-001`, `NFR-003`, `NFR-004`, `DR-005` verified end-to-end against integrated code via release binaries.
- **Acceptance criteria:**
  - [x] AC-1: `demo_s001.ps1` exits `0` with `>= 18.0 dB` attenuation and passing `--assert-budgets` on both profiles.
- **Demo (integration task):** `pwsh -NoProfile -File scripts/demos/demo_s001.ps1` → `=== Slice S-001 DSP & Offline WAV Demo PASSED ===`
- **Assumptions & limitations:** none
- **Spec impact:** none
