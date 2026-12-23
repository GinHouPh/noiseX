---
task: TASK-029
session: opencode-20261223
completed_at: 2026-12-23T00:00:00Z
pr: direct-to-main (human-directed "implement with the reference"; no claim branch pushed)
---

### Verification Evidence: TASK-029
- **Files created:** `crates/noisex-app/src/panels/skeuo.rs`, `crates/noisex-app/tests/skeuomorphic_surface.rs`
- **Files modified (within scope):** `crates/noisex-app/src/theme.rs`, `crates/noisex-app/src/strings.rs`, `crates/noisex-app/src/panels/mod.rs`, `crates/noisex-app/src/panels/suppression_dial.rs`, `crates/noisex-app/src/panels/header.rs`, `crates/noisex-app/src/panels/dsp_card.rs`, `crates/noisex-app/src/panels/meters_strip.rs`, `crates/noisex-app/tests/theme_accessibility.rs`
- **Files modified outside the original TASK-029 INCLUDED list (specs, same change):** `.specs/state/change_requests.md` (`CR-008`), `.specs/contracts/design_system.md`, `.specs/contracts/ui_contracts.md`, `.specs/implementation/frontend_guide.md`, `.specs/execution/milestones.md` (`S-007`), `.specs/execution/tasks.md` (`TASK-029`) — planner-owned artifacts of the CR itself.
- **Tests seen failing first:** initial compile errors on egui 0.38 APIs (`StrokeKind` arg, `Role` rename, `scope_id`) fixed in-place; `test_cr006_evolved_tokens_meet_wcag_aa_contrast` failed on the superseded bright arc vs light card pair — repointed to the CR-008 dark strip tokens (bright cyan now asserted on the dark bezel in `skeuomorphic_surface.rs`).
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0
  - `cargo clippy -j 2 --workspace --all-targets -- -D warnings` → exit 0
  - `cargo test -j 2 --workspace` → all suites ok (incl. `studio_dark_evolved` dial mapping/keyboard, `skeuomorphic_surface` 4, `theme_accessibility` 5, `hotkeys_and_autostart` regression, `tray_idle_and_mem`)
  - `cargo deny check advisories bans licenses sources` → all ok
  - `bash .specs/tools/specs.sh check --strict` → 0 failures, 0 warnings
  - `bash .specs/tools/specs.sh scope TASK-029` → only pre-existing untracked user files flagged (`noiseX-v1.0.0-….zip`, `noisex-studio-dark-evolved-mockup.svg`); no change file out of scope.
- **Rules & invariants:**
  - Behaviour unchanged: same `EngineHandle` calls (`set_suppression_strength`, `set_denoiser_profile`, `set_bypass`, `set_mic_monitor`, `start_engine`/`stop_engine`, `refresh_endpoints`), same strings (+ `LABEL_CARD_OFF`), dial pure mapping fns untouched.
  - Reference invariants honoured: fixed bezels/tracks, rotor-only rotation, toggle/power state always as text (`ON`/`OFF`, Start/Stop), LED cyan only on dark bezels/pills.
  - `#![forbid(unsafe_code)]` intact; hidden-to-tray zero-draw preserved (`test_hidden_tray_zero_repaints_preserved` green).
- **Acceptance criteria:**
  - [x] Rotor drag/keys/readout + red power centre behave as TASK-025; Bypass + Test Mic toggles show text state; Eco/Max switch-bank shows selected text + LED; header keys keep enabled semantics; AA contrast on the light palette test-gated.
  - [ ] Human-verified visual walkthrough against the reference (pending — run the app and compare; layout is flow-based at 420×560, not the reference's fixed 564×800).
- **Assumptions & deviations:** Implemented directly on `main` per human direction (no claim-branch push; other agent's 28 tasks all done, tree was clean). Unmapped reference elements (jog, mini-knobs, faders, volume, playback/record transport, grille) per `CR-008`. Baseline `baseline/v1.5` left for the human to tag.
- **Spec impact:** `CR-008` applied (supersedes `CR-006` visuals); `S-007`/`TASK-029` complete pending human visual walkthrough.
