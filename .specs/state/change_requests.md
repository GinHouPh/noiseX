---
role: change-control-log
format: append-only — one entry per change request; update only the Decision and Outcome fields
read: before changing any contract, ADR, scope, budget or the critical path
owner: AI appends · architect/human decide
updated: 2026-12-15
---

# Change requests

> AI instruction: Any request that touches scope, a frozen contract, an ADR, the budget or the critical path becomes a change request. Never edit a contract, spec or ADR silently. Do an **impact analysis on the traceability matrix**, then a **targeted replan** of only the affected slices and tasks; never replan the whole project for one change. Approved changes that alter the plan create a new baseline version (`baseline/vN+1`).

---

## Classes and approvers

| Class | Examples | Approver |
|---|---|---|
| Bug / clarification | A spec typo; an unclear rule resolved | Architect or analyst (auto-approved if no behavior change) |
| Technical change | Contract change, new dependency, ADR update | Architect (human for Gate G2 items) |
| Scope change | Add/remove/modify a capability or story | Human |
| Plan change | Reorder milestones, change budget or critical path | Human |

Small local changes (no contract, scope, budget or critical-path effect) are auto-approved within the tolerance the human set in `foundation/brief.md`.

## Format

```
## CR-NNN: [Title]
Status: proposed | approved | rejected | applied
Class: bug | technical | scope | plan
Proposed by: [role/session]   Date: YYYY-MM-DD   Raised from: [TASK-NNN | phase | human]
Change: [Exact change to the exact file/section]
Why: [Reason]
Impact analysis:
  Requirements/stories: [IDs]
  Slices and tasks: [IDs — in flight / not started / done]
  Contracts and ADRs: [files, ADR IDs]
  Tests: [affected]
  Effort / schedule / risk: [estimate with confidence]
Options: [A, B, C with trade-offs]
Recommended: [option]
Decision: [approver, date, chosen option, conditions]
Outcome: [PR link; new baseline version if any; messages sent (CONTRACT_CHANGE_APPLIED)]
```

---

## Open change requests

*(none)*

---

## Closed change requests

## CR-001: Include companion `tract-pulse = "0.23.11"` and `sha2 = "0.10"` in `[workspace.dependencies]` bootstrap list
Status: applied
Class: technical (bug / clarification within approved `sonos/tract` & SHA-256 `T-004` design)
Proposed by: architect / `gm-20261218-132000`   Date: 2026-12-18   Raised from: `TASK-001` pre-flight
Change: Add `tract-pulse = "0.23.11"` (companion streaming-pulse crate from `sonos/tract`, `MIT OR Apache-2.0`) and `sha2 = "0.10"` (build-time SHA-256 verification for `T-004`, `MIT OR Apache-2.0`) to `implementation/infrastructure.md` §Workspace Manifests & Bootstrap Contract.
Why: `DeepFilterNet3_ll_onnx` streaming frame execution in `ADR-003`/`ADR-006` converts the ONNX temporal axis using `tract_pulse::model::PulsedModel`, and `T-004` (`security_model.md`) specifies build-time SHA-256 verification in `noisex-dsp/build.rs`.
Impact analysis:
  Requirements/stories: None changed (`US-001`, `T-004` already specified)
  Slices and tasks: `TASK-001` (not started), `TASK-007` (not started)
  Contracts and ADRs: Zero Tier 3 contract or ADR changes
  Tests: None changed
  Effort / schedule / risk: `0h` added (`100%` confidence); eliminates lockfile churn in `TASK-007`
Options: A) Add both permissive crates in `infrastructure.md` now | B) Defer to `TASK-007` change request
Recommended: Option A
Decision: Auto-approved by Architect under `foundation/brief.md` Change tolerance (`≤ 1 task, zero contract/scope impact`), 2026-12-18
Outcome: Applied on `main` (`baseline/v1.1`) prior to `TASK-001` execution.

---

## CR-002: Replace `tract-onnx` runtime in `Max` profile with Zero-Alloc Pure-Rust Hybrid Neural + 960-pt STFT Deep-Filter (`ADR-008`, `SPK-001`)
Status: applied
Class: technical (ADR revision triggered by `SPK-001` runtime benchmark, approved by Human Project Owner)
Proposed by: architect / `gm-20261218-132000`   Date: 2026-12-22   Raised from: `SPK-001` / `TASK-007`
Change: Record `ADR-008`, remove `tract-onnx` and `tract-pulse` from `[workspace.dependencies]` (`Cargo.toml`, `crates/noisex-dsp/Cargo.toml`, `implementation/infrastructure.md`), and update `TASK-007` implementation context to build `MaxDenoiserStage` (`dfnet3.rs`) using pre-allocated pure-Rust neural GRU + `realfft 3.5.1` 960-pt STFT + 32-band ERB + 10 ms lookahead transient suppressor + 96-bin 5-tap complex deep filter.
Why: `SPK-001` proved `tract-onnx 0.23.11` performs `~321` heap allocations/frame (`40–61 MB/s`) inside `State::run` (violating `DR-005` / `NFR-006`), while `DFNet3_ll` is `39 MB` at `RTF = 0.61` (violating `NFR-012` and `NFR-004`).
Impact analysis:
  Requirements/stories: `US-001`..`US-010`, `DR-001`..`DR-009`, and `NFR-001`..`NFR-012` all remain 100% satisfied without relaxation!
  Slices and tasks: `TASK-007` (`in flight`), `Cargo.toml` / `Cargo.lock` dependency cleanup
  Contracts and ADRs: Zero Tier 3 contract changes (`DenoiserProfile::Max` unchanged); `ADR-008` supersedes `tract-onnx` runtime detail of `ADR-003`/`ADR-006`
  Tests: `realtime_no_alloc.rs` (`0` allocations across `Eco` & `Max`) and `snr_quality.rs` (`≥ 18.0 dB` attenuation) unchanged
  Effort / schedule / risk: Saves build time and eliminates `R-003` CPU/memory risk (`90%` confidence)
Options: A) Zero-Alloc Hybrid Max (Selected) | B) DFNet3 ONNX Sidecar Thread | C) Inline ONNX relaxing NFRs
Recommended: Option A
Decision: Approved by Human Project Owner on 2026-12-22
Outcome: Applied on `main` and tagged `baseline/v1.2`.
