# AGENTS.md — noiseX Repository Instructions

Every AI coding agent session working in this repository MUST follow `.specs/` as the authoritative specification system:

1. **Orient first:** Read `.specs/_index.md` and `.specs/state/current_state.md` at the start of every session.
2. **Mode routing:**
   - **Plan mode (`Phase: planning`):** Follow `.specs/agents/planning_pipeline.md`.
   - **Build mode (`Phase: building`):** Follow `.specs/agents/onboarding.md`, `.specs/agents/lifecycle.md`, `.specs/agents/task_execution.md`, and `.specs/coordination/protocol.md`.
   - **Release mode (`Phase: releasing`):** Follow `.specs/agents/verification.md` and `.specs/operations/release_plan.md`.
3. **Canonical commands:** Run only the exact commands listed in `.specs/implementation/infrastructure.md` §Project commands (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check advisories bans licenses sources`, `bash .specs/tools/specs.sh check --strict`).
4. **Hard domain & safety invariants:**
   - `#![forbid(unsafe_code)]` in `noisex-dsp`, `noisex-core`, `noisex-app`, and `noisex-cli` (only `crates/noisex-audio/src/mmcss.rs` may call audited Win32 MMCSS FFI).
   - Zero heap allocations, zero blocking mutex locks, and zero I/O inside real-time audio callbacks and DSP frame loops (`DR-005`).
   - Zero network sockets and zero live-call PCM audio written to disk (`DR-006`, `NFR-007`).
5. **Scope discipline:** Modify only paths matching your claimed task's `Scope boundary: INCLUDED` and verify with `bash .specs/tools/specs.sh scope TASK-NNN` before committing. Never modify frozen contracts (`.specs/contracts/**`) without an approved change request in `.specs/state/change_requests.md`.
