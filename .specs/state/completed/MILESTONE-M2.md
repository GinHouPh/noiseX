---
milestone: M2
completed_at: 2026-12-23T09:40:00Z
verified_by: gm-20261218-132000
---

### Milestone Exit Evidence: M2 — Desktop Ergonomics & Login Launch (R2 v1.1, `S-004`..`S-006`)
- **Tasks completed:** `TASK-021`..`TASK-025` (`5 / 5`; all 25 workspace tasks done)
- **Demo verification on integrated `main`:**
  - `pwsh -NoProfile -File scripts/demos/demo_s004.ps1` → `=== Slice S-004/S-005 R2 Demo PASSED ===` (Eco RTF 0.0150/23 ms, Max RTF 0.0148/33 ms, `noiseX.exe` 13.88 MB)
  - `cargo test --workspace` → exit 0 (FLOW-001..FLOW-006 green); `cargo clippy -D warnings` → exit 0; `specs.sh check --strict` → `0/0`
  - GitHub CI on `main` green for completed runs (8m03s latest completed prior to this record)
- **Delivered:** TX Mute (`DR-010`), rebindable global hotkeys (`Ctrl+Alt+B`/`Ctrl+Alt+M`, tray `Mute TX`), opt-in HKCU `--minimized` login auto-launch (`DR-011`), Studio Dark Evolved reskin (SuppressionDial, cards, gradient canvas; `CR-006`, `baseline/v1.4`).
- **Deferred / pending human verification:** live VB-Cable UAT (UAT-01..05, waived at G4, still not performed on real hardware); TASK-025 visual mockup walkthrough; signed installer (no code-signing certificate — see draft `CR-007`).
- **Next:** draft next-improvement plan `CR-007` (v1.1.0 release cut, UAT closure, unsigned WiX MSI, dependency cleanup); implementation on approval.
