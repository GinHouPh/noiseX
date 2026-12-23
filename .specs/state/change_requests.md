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

## CR-006: Studio Dark Evolved UI reskin — circular Suppression dial, gradient canvas, mode/endpoint cards (`S-006`)
Status: applied
Class: technical (frozen-contract amendment to `design_system.md` / `ui_contracts.md`; no scope, capability, API, or dependency change)
Proposed by: architect (human-approved mockup direction, 2026-12-22)   Date: 2026-12-22   Raised from: human request (reference image review; adapted SVG mockup approved as v1)
Change: On approval only (not yet applied): (1) `contracts/design_system.md` — add gradient-canvas and dial/card tokens evolved from the current Studio Dark tokens (`#111418` / `#1A1F26` / `#242B35` / `#38BDF8` / `#34D399` retained as base), radius `md` raised for cards/dial (`16px`), keep all WCAG 2.2 AA pairs and `NFR-010` (status always color + text/icon); explicitly reject photo hero, vertical title text, rainbow dial, and phone-shell framing from the reference. (2) `contracts/ui_contracts.md` — `DspControlsCard`: horizontal Suppression Strength slider replaced by a circular dial widget (drag + keyboard `±1%`/`±5%`, `0–100%`, calls `set_suppression_strength` unchanged); `HeaderStatusBar`: gradient header with status dot + `Running`/`Bypassed` pill; `PipelineRoutingCard` / `LiveMetersAndMonitorStrip`: Eco/Max/Bypass and endpoint entries rendered as labeled cards (text + icon + color, never color alone — selected state is text, not color only). (3) `implementation/frontend_guide.md`: add dial widget pattern (`egui::Painter`, no new dependency). No `EngineHandle`, `AppConfig`, tray, or Advanced Drawer behavior changes; hidden-to-tray `0%` GPU rule (`NFR-005`) unchanged.
Why: Human-approved v1 mockup showed the reference image's dial/card/gradient language adapted to a calm desktop utility is clearer for the primary control (suppression) without the reference's accessibility and maintenance costs; current flat slider/card rendering undersells the main control.
Impact analysis:
  Requirements/stories: `US-001`, `US-002`, `US-008` unchanged (same controls, same engine calls); `NFR-005`, `NFR-010` must stay satisfied (contrast test + keyboard/UAT). No capability/story added or removed.
  Slices and tasks: New slice `S-006` (M2 follow-up, depends on `S-003`); new `TASK-025` (not started, depends on `TASK-022` to serialize `noisex-app` file ownership). No done task (`TASK-017`/`TASK-018`) modified.
  Contracts and ADRs: `design_system.md`, `ui_contracts.md`, `frontend_guide.md` amended only after approval; no ADR superseded (no architecture/stack change — still `eframe`/`egui`, `#![forbid(unsafe_code)]` intact); derived files (`dependency_graph.md`, `sprint_plan.md`, `traceability.md`, `task_board.md`) regenerated at approval.
  Tests: extend `crates/noisex-app/tests/theme_accessibility.rs` (any new token pairs `≥ 4.5:1`); new `crates/noisex-app/tests/studio_dark_evolved.rs` (dial value↔angle mapping, keyboard steps, selected-card text state, hidden-tray zero repaint preserved).
  Effort / schedule / risk: `TASK-025` ~5h active (`4–7h`, `70%` confidence); risks: custom dial keyboard/AccessKit parity with the old slider (mitigate: keep slider semantics + `±1%`/`±5%` steps as tests first), gradient stops failing AA contrast (mitigate: text never sits on gradient; contrast test gates merge).
Options: A) Studio Dark Evolved dial + cards (Selected — mockup approved) | B) Faithful neon/phone replica from reference image (rejected: photo assets, vertical text, rainbow dial breaks `NFR-010` semantic colors) | C) Keep current Studio Dark UI unchanged (rejected by human, 2026-12-22)
Recommended: Option A
Decision: Approved by Human Project Owner on 2026-12-22 — mockup approved ("approved, looks nice for the first version"), then "proceed" given on the CR/task drafts; Option A selected
Outcome: Contract amendments applied 2026-12-22 (`design_system.md` Evolved tokens + `SuppressionDial`/`ModeCard`, `ui_contracts.md` dial/header/cards, `frontend_guide.md` dial pattern); `S-006`/`TASK-025` drafted; tagged `baseline/v1.4`. `TASK-025` claimable after `TASK-022` (done); `CONTRACT_CHANGE_APPLIED` sent on claim.

---

## CR-007: Next improvements after M2 — v1.1.0 release cut, live-UAT closure, unsigned WiX MSI, dependency cleanup (PARTIALLY APPROVED)
Status: partially-approved
Class: scope (new follow-up tasks only; no frozen-contract change proposed yet)
Proposed by: architect / `gm-20261218-132000`   Date: 2026-12-23   Raised from: M2 exit review (`MILESTONE-M2.md`)
Change: Next-improvement plan (no frozen-contract change):
  1. **Live VB-Cable UAT closure (human-led):** install VB-Cable (+ second cable), execute `release_plan.md` §2 UAT-01..05 on physical hardware incl. TASK-025 visual walkthrough vs `noisex-studio-dark-evolved-mockup.svg`; record results in the milestone/human-session notes. Blocked on hardware/user session, not code. NOT approved for task authoring yet — remains a pending human verification.
  2. **v1.1.0 release cut:** align workspace version (`0.1.0` → `1.1.0`), add a reproducible packaging script (portable ZIP + SHA-256 + size budget), verify budgets via `demo_s004.ps1`; tag `v1.1.0` and publish the GitHub Release only after explicit human sign-off. APPROVED (implement + verify; publish gated). **DONE 2026-12-23:** tag `v1.1.0` at `a49390b` + GitHub Release published with portable ZIP (SHA-256 `7A9017BDD5938D62E6AD32E887DA0FE272AB7E03AC784189D11A3B1F1523391B`; provenance rebuild reproduced the hash byte-for-byte).
  3. **Unsigned WiX MSI installer:** per-user MSI (no admin) installing `noiseX.exe` + `noisex-cli.exe` with Start-menu entry and optional login-launch registration; code signing deferred until a certificate is procured (SmartScreen reputation noted). Winget manifest only after MSI exists and is signed/published. DEFERRED — WiX toolset not installed on the dev host; needs a toolset/signing decision before authoring.
  4. **Dependency hygiene:** drop verified-unused deps (`thiserror` in `noisex-dsp`, `noisex-dsp` in `noisex-audio`) flagged by `cargo::unused_dependencies`; keep `cargo deny` clean. APPROVED.
Why: M1+M2 shipped (`v1.0.0` + R2 features on `main`); remaining gaps are hardware UAT evidence, release packaging, and minor hygiene — in that order.
Impact analysis:
  Requirements/stories: no new capability (`CAP-007`/`CAP-008` already delivered); items 1–2 close verification/release debt, item 3 is packaging only.
  Slices and tasks: `TASK-026` (item 4, hygiene) and `TASK-027` (item 2, RC build + packaging) authored in `tasks.md` 2026-12-23; item 1 stays human-led (no task), item 3 deferred (no task until toolset/signing decision).
  Contracts and ADRs: none changed.
  Tests: item 1 is manual UAT record; item 3 would need install/uninstall smoke in CI (not authored).
  Effort / schedule / risk: item 1 ~1h human session; item 2 ~2h; item 3 ~4–6h; item 4 ~1h. Risks: unsigned MSI SmartScreen friction (mitigate: keep portable ZIP primary).
Options: A) Approve items 1+2+4 now, WiX MSI after signing decision (Recommended) | B) Approve all incl. unsigned MSI immediately | C) Hold at current `main` (no release cut)
Recommended: Option A
Decision: Partially approved 2026-12-23 by Human Project Owner (guided questions): items 2+4 approved for immediate implementation and automated verification; item 3 (WiX MSI) deferred pending WiX toolset/signing decision; item 1 (live UAT) remains human-led and is not authored as a task. GitHub Release publish for `v1.1.0` still requires explicit human sign-off after RC evidence.
Outcome: Partially complete — item 2 **DONE** (`v1.1.0` published 2026-12-23; `TASK-027`) and item 4 **DONE** (`TASK-026`); plus unplanned CI-flake repair `TASK-028`. Item 1 (live UAT) and item 3 (WiX MSI) remain open, human-led.

---

## CR-008: Skeuomorphic control-surface reskin — light metal panel, rotor-only rotary dial, toggles, switch-bank, transport keys (`S-007`)
Status: approved
Class: technical (supersedes the *visual* layer of `CR-006`/`baseline/v1.4`; no scope, capability, API, config, tray, or dependency change)
Proposed by: architect   Date: 2026-12-23   Raised from: human direction ("design reference is given lets implement with the reference", 2026-12-23; reference `skeuomorphic_control_surface_reference_v2.html`)
Change: Replace the Studio Dark Evolved *appearance* with the supplied skeuomorphic audio-hardware control surface, mapped only onto controls that already exist: (1) light brushed-metal panel (`#B5B5B5` base, raised `#EEEEEE→#999999`, recessed `#858585→#D0D0D0`, ink `#252525`) in `contracts/design_system.md` + `theme.rs` (token *values* change, names kept; bright cyan/emerald reserved for LED/dial decoration on dark bezels, status *text* uses dark-on-light AA variants). (2) Reference rotary (fixed bezel, only the rotor turns, drag + `±1%`/`±5%` keyboard, `-135°..+135°`) → repaint of the existing `SuppressionDial` (behaviour, mapping fns, and centre Start/Stop unchanged; centre restyled as the reference red power button, off-state desaturated). (3) Reference ON/OFF + pill toggles → header Bypass toggle and meters `"Test Mic"` toggle (custom `toggle_switch`, same `set_bypass`/`set_mic_monitor` calls). (4) Reference switch-bank cells → Eco/Max profile selector in `DspControlsCard` (selected cell = LED dot + `ON` text, same `set_denoiser_profile`). (5) Reference transport keys → header Start/Stop + Refresh Devices keys (same calls). (6) Reference LED → header status LED on a dark pill beside the routing status text. Explicitly **not** mapped (no existing engine control; inventing one would be a scope/API change): jog dial, mini-knobs, vertical faders, master-volume knob, mono/stereo bank (RX channel mode stays in the Advanced Drawer, rendering on the light visuals), equalizer/grille decoration, and the record key — live-call audio is never recorded (`DR-006`/`NFR-007`). `ui_contracts.md` component notes + `implementation/frontend_guide.md` skeuomorphic widget pattern amended accordingly.
Why: Human direction after the `CR-006` reskin shipped (all 28 tasks done, `baseline/v1.4`): the supplied hardware-surface reference is now the desired look. Behaviour, accessibility, and hidden-tray rules are unchanged; only materials/widgets change.
Impact analysis:
  Requirements/stories: `US-001`, `US-002`, `US-003`, `US-008`, `NFR-005`, `NFR-010` unchanged (identical engine calls, strings, keyboard semantics); contrast pairs re-verified for the light palette (bright LED/status colors only on dark bezels/pills).
  Slices and tasks: New slice `S-007` + `TASK-029` (not started at drafting); no done task modified (`CR-006`/`TASK-025` behaviour retained, visuals superseded).
  Contracts and ADRs: `design_system.md`, `ui_contracts.md`, `frontend_guide.md` amended herewith; no ADR superseded; new baseline `baseline/v1.5` candidate on merge (human tags).
  Tests: `theme_accessibility.rs` pairs updated to the light palette; `studio_dark_evolved.rs` dial mapping/keyboard tests must stay green unchanged (pure functions untouched); new `skeuomorphic_surface.rs` (toggle/power state labels, LED-on-dark pair contrast, recessed track pairs).
  Effort / schedule / risk: `TASK-029` ~6h active (`5–8h`, `65%` confidence); risks: egui has no CSS gradients/shadows (mitigate: layered painter shapes — offset shadow rect, highlight/shadow bevel lines, concentric bead circles; no per-frame allocation beyond shapes), light-palette AA failures (mitigate: dark text/status variants + contrast tests first), `app.rs` hotkey/startup paths disturbed by layout edits (mitigate: `app.rs` touched only for the canvas paint call, hotkey tests are regression).
Options: A) Skeuomorphic reskin mapped to existing controls (Selected — human direction) | B) Keep shipped `CR-006` Studio Dark Evolved look | C) Literal 564×800 absolute-position replica (rejected: fixed layout vs `420×560` resizable window, decorative controls with no engine function)
Recommended: Option A
Decision: Approved by Human Project Owner on 2026-12-23 ("design reference is given lets implement with the reference")
Outcome: Applied 2026-12-23 with `TASK-029` (evidence `state/completed/TASK-029.md`; all canonical gates green); baseline `baseline/v1.5` to be tagged by the human. `CONTRACT_CHANGE_APPLIED` for the `CR-006` visual supersession recorded here. Human visual walkthrough vs the reference still pending.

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

---

## CR-004: Promote R2 ergonomics into Milestone M2 — Global Hotkeys + TX Mute (`CAP-007`) and Login Auto-Launch (`CAP-008`); installer deferred
Status: approved
Class: scope (add capabilities/stories to R2 wave) + technical (config fields, `EngineHandle::set_tx_mute`, two new workspace dependencies)
Proposed by: architect / `gm-20261218-132000`   Date: 2026-12-22   Raised from: Gate G4 exit / M2 rolling-wave detailing (`S-004`, `S-005`)
Change: Promote `CAP-007`/`CAP-008` from deferred R2 to detailed M2 scope: add stories `US-011` (rebindable global hotkeys, defaults `Ctrl+Alt+B` Bypass / `Ctrl+Alt+M` TX Mute) and `US-012` (opt-in `HKCU\...\Run` login auto-launch with `--minimized`); add domain rules `DR-010` (TX Mute silences TX output, RX unaffected) and `DR-011` (login auto-launch is HKCU-only, user-toggled, `--minimized` hidden-to-tray start); add `AppConfig` fields `launch_at_login` (bool, `false`), `hotkey_bypass` (`"Ctrl+Alt+B"`), `hotkey_tx_mute` (`"Ctrl+Alt+M"`) across `data_model.md`/`database_schema.md`; add `EngineHandle::set_tx_mute(bool)` to `api_contracts.md` and Advanced Drawer controls to `ui_contracts.md`; detail `S-004`/`S-005` in `milestones.md` + flow `FLOW-006` in `user_flows.md`; add tasks `TASK-021`..`TASK-024`. Defer the signed MSI/Winget installer from `S-005` (no code-signing certificate in repo; portable ZIP remains the v1.x distribution).
Why: `S-004`/`S-005` were rolling-wave placeholders ("to be authored at M1 exit"); M1 shipped `v1.0.0` at Gate G4 (`ADR-009`).
Impact analysis:
  Requirements/stories: `CAP-007`→`US-011`, `CAP-008`→`US-012` (new); `US-001`..`US-010`, `DR-001`..`DR-009` unchanged. New rules `DR-010`, `DR-011`.
  Slices and tasks: `S-004`/`S-005` detailed; new `TASK-021` (core TX-mute + config), `TASK-022` (app hotkeys + login launch), `TASK-023` (FLOW-006 E2E), `TASK-024` (demo_s004 + README). No done task modified.
  Contracts and ADRs: `data_model.md`, `database_schema.md`, `api_contracts.md`, `ui_contracts.md`, `user_flows.md` extended additively (no existing field/signature changed); no ADR superseded. New deps `global-hotkey` + `winreg` (permissive, safe APIs respecting `#![forbid(unsafe_code)]`) to be added by `TASK-022`.
  Tests: new `tx_mute_and_hotkey_config.rs` (core), `hotkeys_and_autostart.rs` (app), `e2e_flow006_hotkeys_and_login_launch.rs` (core), `demo_s004.ps1`.
  Effort / schedule / risk: ~11h active (`10–16h` M2 envelope, `70%` confidence); risks: hotkey registration failure must degrade to tray-only control; registry writes must be HKCU-only behind explicit toggle.
Options: A) Hotkeys + auto-start, installer deferred (Selected) | B) Full M2 incl. unsigned WiX MSI | C) Hotkeys only
Recommended: Option A
Decision: Approved by Human Project Owner on 2026-12-22 (Gate G1-R2 scope review: TX output-silence mute semantics; defaults `Ctrl+Alt+B`/`Ctrl+Alt+M`; installer deferred for lack of signing certificate)
Outcome: Planning applied on `main`; new baseline `baseline/v1.3` to be tagged with this change. CONTRACT_CHANGE_APPLIED to be sent to implementation sessions on `TASK-021` claim.
