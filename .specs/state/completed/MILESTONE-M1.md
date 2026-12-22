---
milestone: M1
completed_at: 2026-12-22T14:05:00Z
verified_by: gm-20261218-132000
---

### Milestone Exit Evidence: M1 — MVP Voice Call Engine v1.0 (`S-001`..`S-003`)
- **Tasks completed:** `TASK-006`..`TASK-020` (`15 / 15`; all 20 workspace tasks done)
- **Demo verification on integrated `main`:**
  - `pwsh -NoProfile -File scripts/demos/demo_s003.ps1` -> `=== Slice S-003 Full MVP Demo PASSED ===`
  - `specs.sh check --strict` -> `0 failure(s), 0 warning(s)`
  - `cargo fmt --all -- --check` -> exit 0; `cargo clippy --workspace --all-targets -- -D warnings` -> exit 0
  - `cargo test --workspace` -> exit 0 (FLOW-001..FLOW-005 E2E all green)
  - `cargo deny check advisories bans licenses sources` -> all ok
- **Goal scorecard (measured, TASK-020):** Eco RTF 0.019 / 23 ms / 26.7 dB; Max RTF 0.020 / 33 ms / 36.7 dB; `noiseX.exe` 13.8 MB; 0 XRuns in ±150 ppm soaks.
- **Lessons calibrated:**
  - egui 0.38: closures returning errors need `InnerResponse::inner`; `ComboBox::show_ui` returns `Option<R>`; `CollapsingResponse::body_returned`.
  - FLOW-001 exposed a real defect (TASK-019): full-mode validation blocked "Test Mic" with 0 virtual cables; fixed via `RoutingValidator::validate_monitor_output`.
- **Next gate:** Gate G4 Release (human) — live VB-Cable UAT UAT-01..05 (`release_plan.md` §2) pending on a host with VB-Cable installed.
