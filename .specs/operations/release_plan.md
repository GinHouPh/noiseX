---
tier: ops
role: release-readiness-and-goal-scorecard
depends-on: domain/capabilities.md · domain/nfr.md · implementation/infrastructure.md · execution/milestones.md
feeds-into: operations/handoff.md · state/learning_log.md
owner: verifier collects evidence · AI-drafted · human approves at Gate G4
updated: 2026-12-18
---

# Release plan & goal scorecard (`noiseX v1.0.0`)

> AI instruction: Release proves the **whole product** meets the goal, not only that individual tasks passed. The verifier collects evidence for every row below after `TASK-020`, the independent critic reviews it, and the Human Project Owner makes the final ship decision at **Gate G4**.

---

## 1. Release checklist (evidence required for each row)

| Check | Evidence | Status |
|---|---|---|
| Requirement coverage: `US-001`..`US-010` and `DR-001`..`DR-009` traced to passing tests | `state/traceability.md` + `cargo test --workspace` log | ☐ |
| Acceptance: all 5 E2E user flows (`FLOW-001`..`FLOW-005`) and slice demos (`demo_s000`..`demo_s003`) green | CI run + `state/completed/TASK-020.md` | ☐ |
| Non-functional: all 12 Must NFRs (`NFR-001`..`NFR-012`) verified against numeric targets | `noisex-cli bench --profile both --assert-budgets` + 60-min drift soak report | ☐ |
| Security & privacy: `#![forbid(unsafe_code)]`, `cargo deny check`, `clippy.toml` zero-network audit, `privacy_fs_guard`, SHA-256 weight check (`T-001`..`T-006`) | CI security & `cargo deny` report | ☐ |
| Persistence & recovery: `config.toml` atomic write + corrupt `.bak` recovery rehearsed | `crates/noisex-core/tests/config_persistence.rs` output | ☐ |
| Operations: `operations/runbook.md` troubleshooting & portable ZIP rollback procedure tested | Runbook verification entry | ☐ |
| Documentation: `README.md` (VB-Cable Outbound/Inbound/Bidirectional guide), `THIRD_PARTY_NOTICES.md`, `AGENTS.md` | File links on `main` | ☐ |
| Compliance: 100% permissive license report (`BSD-3`, `MIT`, `Apache-2.0`) & zero Steinberg SDK redistribution | `cargo deny check licenses` report | ☐ |
| Known issues reviewed: zero open `critical` or `high` defects in `state/known_issues.md` | `state/known_issues.md` audit | ☐ |

## 2. UAT (User Acceptance Testing on Live Windows Desktop)

| Scenario | Persona | Source flow / story | Result | Signed off by |
|---|---|---|---|---|
| **UAT-01:** First-launch auto-suggestion + `"Test Mic"` (`≤ 2` clicks), profile hot-swap (`Eco` ↔ `Max`), strength slider, and auto-shutoff when closing window to tray | Maya (`Voice Call User`) | `FLOW-001` / `US-001`, `US-002`, `US-008`, `US-009` | ☐ | Human Owner |
| **UAT-02:** Live Teams/Zoom/Discord Outbound call via VB-Cable (`Physical Mic → noiseX → CABLE Input`) suppressing keyboard typing & fan noise | Maya (`Voice Call User`) | `FLOW-001` / `US-001`, `US-003` | ☐ | Human Owner |
| **UAT-03:** Attempt single-cable `Bidirectional` (confirm `Feedback Loop Guard` blocks howl), then run 2-cable `Bidirectional` (`CABLE-A` + `CABLE-B`) for 60 minutes with `0` XRuns | Maya / Alex | `FLOW-002` / `US-003`, `US-006` | ☐ | Human Owner |
| **UAT-04:** Switch RX between `MonoCentered` and `DualStereo` on panned stereo voice call; test ASIO interface input → WASAPI VB-Cable output (if ASIO hardware/ASIO4ALL present) | Alex (`Power Audio User`) | `FLOW-003` / `US-004`, `US-005` | ☐ | Human Owner |
| **UAT-05:** Unplug USB mic or headset mid-call while minimized to tray → verify sibling stream survives and unplugged stream auto-resumes within `≤ 3 s` of replug | Maya (`Voice Call User`) | `FLOW-004` / `US-007`, `US-009` | ☐ | Human Owner |

## 3. Rollout & rollback strategy

- **Artifact:** Portable `noiseX-v1.0.0-x86_64-pc-windows-msvc.zip` (`noiseX.exe`, `noisex-cli.exe`, `README.md`, `THIRD_PARTY_NOTICES.md`).
- **Staged rollout:**
  1. `v1.0.0-rc1` local workstation dogfooding across 3+ live voice calls (`60+` min soak).
  2. Tag `v1.0.0` release after Gate G4 sign-off.
- **Rollback trigger:** Any unrecovered XRun flood, audio feedback regression, or crash on Windows 10/11 audio device switch.
- **Manual rollback procedure (< 1 minute):** Quit `noiseX` from System Tray (`Quit noiseX`), switch call app mic back to physical microphone (or launch previous portable `.zip` binary; `config.toml` uses backward-tolerant `#[serde(default)]`).

## 4. Readiness (go / no-go)

| Criterion | Threshold | Current | Go? |
|---|---|---|---|
| Open `critical` or `high` defects | `0` | — (Plan mode) | ☐ |
| Must stories (`US-001`..`US-010`) verified | `100%` (`10 / 10`) | `0 / 10` | ☐ |
| Must NFRs (`NFR-001`..`NFR-012`) met | `100%` (`12 / 12`) | `0 / 12` | ☐ |
| Rollback & corrupt-config recovery tested | `yes` | — | ☐ |
| Live Windows + VB-Cable UAT signed off | `5 / 5` scenarios | `0 / 5` | ☐ |

## 5. Release notes template (`v1.0.0`)

- **Highlights:** Dual pure-Rust neural engines (`Eco` RNNoise + `Max` DeepFilterNet3 low-latency), Outbound/Inbound/Bidirectional virtual-cable pipelines with PI clock-drift compensation, `Feedback Loop Guard`, WASAPI + optional ASIO, `"Test Mic"` self-audition, `< 80 MB` RAM & `0%`-GPU system tray mode, and `noisex-cli`.
- **Known limitations:** Requires user-installed Virtual Audio Cable (e.g., VB-Cable for single direction; VB-Cable A+B for Bidirectional); Global Hotkeys and Windows Startup Auto-Launch arrive in `v1.1` (`R2`).

## 6. Goal scorecard (reviewed at Gate G4)

| Objective | Metric | Target | Delivered / measured | Evidence | Met? |
|---|---|---|---|---|---|
| `OBJ-001` | End-to-end added pipeline latency | `≤ 25.0 ms` (`Eco`) · `≤ 35.0 ms` (`Max`) | *(measured at M1 exit)* | `noisex-cli bench` | ☐ |
| `OBJ-002` | Continuous 60-min dual-clock stability | `0` unrecovered XRuns · `±2.0 ms` drift bound | *(measured at M1 exit)* | `drift_stability` + UAT-03 | ☐ |
| `OBJ-003` | Voice background noise suppression | `≥ 18.0 dB` noise floor attenuation · `0` NaNs · `peak ≤ -0.1 dBFS` | *(measured at M1 exit)* | `snr_quality` + `noisex-cli process` | ☐ |
| `OBJ-004` | CPU, RAM & hidden-tray GPU footprint | `RTF ≤ 0.05` (`Eco`) / `≤ 0.20` (`Max`) · `< 80 MB` RAM · `0%` tray GPU | *(measured at M1 exit)* | `bench_rtf` + `tray_idle_and_mem` | ☐ |
| `OBJ-005` | Safe routing & onboarding self-test | `100%` feedback loops blocked · `≤ 2`-click `"Test Mic"` | *(measured at M1 exit)* | `routing_validator` + UAT-01/03 | ☐ |

| Capability | Stories done / total | Notes |
|---|:-:|---|
| `CAP-001` Hybrid Voice DSP Chain | `0 / 2` (`US-001`, `US-002`) | `S-001` |
| `CAP-002` 3-Way Routing & Drift Engine | `0 / 2` (`US-003`, `US-004`) | `S-002` |
| `CAP-003` Multi-Backend Discovery, Loop Guard & Resilience | `0 / 3` (`US-005`, `US-006`, `US-007`) | `S-002` |
| `CAP-004` Mic Monitor & Live Diagnostics | `0 / 1` (`US-008`) | `S-003` |
| `CAP-005` Compact Pure-Rust GUI, Tray & Config | `0 / 1` (`US-009`) | `S-003` |
| `CAP-006` Offline CLI Harness (`noisex-cli`) | `0 / 1` (`US-010`) | `S-001` |
