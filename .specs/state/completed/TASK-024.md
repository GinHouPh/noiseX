---
task: TASK-024
session: gm-20261218-132000
completed_at: 2026-12-23T08:45:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-024
- **Files created:** `scripts/demos/demo_s004.ps1`
- **Files modified (within scope):** `README.md`
- **Files modified outside scope:** NONE (`specs.sh scope TASK-024 main` → `scope OK`)
- **Tests seen failing first:** `pwsh -File scripts/demos/demo_s004.ps1` exited `1` (`README.md missing required R2 content: Keyboard Shortcuts`) before the README update (tests-first commit `862d9a5`).
- **Commands run:**
  - `pwsh -NoProfile -File scripts/demos/demo_s004.ps1` → exit 0, `=== Slice S-004/S-005 R2 Demo PASSED ===`
    - [1/5] `cargo fmt --check` + `cargo clippy --workspace --all-targets -- -D warnings` → ok
    - [2/5] FLOW-006 (2) + tx_mute (3) + hotkeys/autostart (3) suites → ok
    - [3/5] `cargo test --workspace` → all suites ok (FLOW-001..FLOW-006)
    - [4/5] bench: Eco RTF 0.0150 latency 23 ms; Max RTF 0.0148 latency 33 ms; `noiseX.exe = 13.88 MB` (< 25 MB)
    - [5/5] `specs.sh check --strict` → `0 failure(s), 0 warning(s)`
- **Rules & invariants:**
  - README documents defaults `Ctrl+Alt+B`/`Ctrl+Alt+M`, rebind/unbound semantics, TX Mute vs Bypass, tray `Mute TX`, and opt-in HKCU `--minimized` login launch with `auto_start_pipelines` behavior; installer deferred per `CR-004` (portable ZIP distribution stated).
- **Acceptance criteria:**
  - [x] README complete; `demo_s004.ps1` exits 0.
- **Assumptions & limitations:** Live key-press verification with real call apps remains UAT; automated registration/FLOW-006 evidence is in TASK-022/023.
- **Spec impact:** none
