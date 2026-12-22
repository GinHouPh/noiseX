---
task: TASK-020
session: gm-20261218-132000
completed_at: 2026-12-22T14:05:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-020
- **Files created:** `README.md`, `scripts/demos/demo_s003.ps1`
- **Files modified (within scope):** none besides creations above (+ session/message bookkeeping)
- **Files modified outside scope:** NONE (`specs.sh scope TASK-020 main` -> `scope OK`)
- **Tests seen failing first:** `pwsh -File scripts/demos/demo_s003.ps1` exited `1` with `README.md missing` before the README was written (tests-first commit `03128c4`).
- **Commands run:**
  - `pwsh -NoProfile -File scripts/demos/demo_s003.ps1` -> exit 0, `Slice S-003 Full MVP Demo PASSED`
    - [1/7] `cargo fmt --check`, `cargo clippy -D warnings`, `cargo deny check` (advisories/bans/licenses/sources ok)
    - [2/7] `cargo test --workspace` — all suites green incl. FLOW-001..FLOW-005, drift soaks, WCAG, tray, no-alloc, SNR
    - [3/7] `bench --profile both --assert-budgets`: Eco RTF 0.0190 latency 23 ms; Max RTF 0.0204 latency 33 ms; 0 NaNs
    - [4/7] fixture denoise: Eco 26.67 dB / Max 36.74 dB reduction, peaks -4.01 / -5.37 dBFS
    - [5/7] `devices`: 2 endpoints discovered on this host (0 virtual cables — VB-Cable not installed here)
    - [6/7] release build: `noiseX.exe = 13.8 MB` (< 25 MB, NFR-012)
    - [7/7] `specs.sh check --strict`: 0 failures, 0 warnings
- **Goal Scorecard (release_plan §6, measured):**
  - `OBJ-001` Latency Eco 23 ms <= 25 / Max 33 ms <= 35 — MET
  - `OBJ-002` 60-min simulated ±150 ppm soaks, 0 XRuns — MET
  - `OBJ-003` Eco 26.67 dB / Max 36.74 dB (>= 18 dB), peak <= -0.1 dBFS, 0 NaNs — MET
  - `OBJ-004` Eco RTF 0.019 <= 0.05 / Max RTF 0.020 <= 0.20; noiseX.exe 13.8 MB < 25 MB — MET
  - `OBJ-005` feedback loops blocked (FLOW-001/002/004 + routing_validator); 1-click Test Mic — MET
- **Acceptance criteria:**
  - [x] `README.md` complete (Outbound 1-cable, Inbound 1-cable, Bidirectional 2-cable VB-Cable setups for Zoom/Teams/Discord; canonical build/test commands)
  - [x] `demo_s003.ps1` exits 0 on integrated branch; full scorecard recorded here
- **Assumptions & limitations:** Live VB-Cable call UAT (release_plan §2 UAT-01..05) still requires a host with VB-Cable installed and human sign-off at Gate G4; this host has 0 virtual cables, so routing/streaming is proven via `MockAudioBackend` E2E suites.
- **Spec impact:** none
