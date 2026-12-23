---
task: TASK-027
session: gm-20261218-132000
completed_at: 2026-12-23T13:55:00Z
pr: agent/gm-20261218-132000
---

### Verification Evidence: TASK-027
- **Files created:** `scripts/release/package_release.ps1`, `crates/noisex-app/tests/release_readiness.rs`
- **Files modified (within scope):** `Cargo.toml` (`[workspace.package] version` + 3 internal path-dep versions `0.1.0` → `1.1.0`), `Cargo.lock` (regenerated)
- **Files modified outside scope (documented deviation):** `crates/noisex-dsp/tests/dependency_hygiene.rs`, `crates/noisex-audio/tests/dependency_hygiene.rs` (commit `7ef12cb`). Reason: the TASK-026 implementation pass ran `cargo fmt --all` (write mode) but the reformat of those test files was never committed and was discarded by the worktree reset, leaving `cargo fmt --all -- --check` failing on `main`. This whitespace-only repair restores the canonical fmt gate; `specs.sh scope TASK-027 main` reports these two files OUT OF SCOPE accordingly. No behavior change (TASK-026 suites still 1/1 green).
- **Tests seen failing first** (tests-first commit `d86b46d`):
  - `test_workspace_version_matches_release_line_1_1` — FAILED: "found 0.1.0"
  - `test_release_packaging_script_exists_and_hashes_zip` — FAILED: script not found
- **Implementation:**
  - Workspace version aligned to the release line: all five crates now report `1.1.0` (release build log: `noisex-dsp v1.1.0`, `noisex-audio v1.1.0`, `noisex-core v1.1.0`, `noisex-app v1.1.0`, `noisex-cli v1.1.0`).
  - `scripts/release/package_release.ps1`: derives the version from `[workspace.package]`, builds `noisex-app` in release mode, asserts exe < 26,214,400 bytes (25 MB), stages `noiseX.exe` + `README.md`, emits `noiseX-<version>-x86_64-pc-windows-msvc.zip` + `.sha256`. Never publishes (asserted by test: no `git push` / `gh release`).
- **RC artifacts (local only, never committed):**
  - ZIP: `target/dist/noiseX-1.1.0-x86_64-pc-windows-msvc.zip` — 6,689,872 bytes (6.38 MB)
  - SHA-256: `7A9017BDD5938D62E6AD32E887DA0FE272AB7E03AC784189D11A3B1F1523391B`
  - `noiseX.exe`: 14,577,664 bytes (13.90 MB) < 25 MB budget
- **Commands run:**
  - `cargo fmt --all -- --check` → exit 0 (after deviation repair)
  - `cargo clippy -j 2 --workspace --all-targets -- -D warnings` → exit 0
  - `cargo test -j 2 --workspace` → exit 0 (incl. `release_readiness` 2/2 green)
  - `cargo deny check advisories bans licenses sources` → all ok
  - `pwsh -NoProfile -File scripts/release/package_release.ps1` → exit 0 (release build 11m22s; artifacts above)
  - `pwsh -NoProfile -File scripts/demos/demo_s004.ps1` → `=== Slice S-004/S-005 R2 Demo PASSED ===` (eco rtf 0.0071038 / 23 ms, max rtf 0.00758337 / 33 ms, `noiseX.exe` 13.9 MB; workspace tests green; `specs.sh check --strict` 0/0)
  - `bash .specs/tools/specs.sh check --strict` → `0 failure(s), 0 warning(s)`
- **Rules & invariants:** No engine/DSP changes; RC artifacts stay out of git; publishing remains human-gated per the `CR-007` decision.
- **Acceptance criteria:** [x] Version `1.1.0`; packaging script reproducibly emits ZIP + SHA-256 with size budget asserted; `demo_s004.ps1` PASSED; evidence written. [ ] `v1.1.0` tag + GitHub Release — **pending explicit human sign-off** (recorded in `CR-007`).
- **Follow-up discovered:** GitHub CI Stage 7 (cold-start smoke) is flaky on shared runners — run `51339405476` failed with 1388 ms > 800 ms budget while the same tree passed 40 minutes earlier (run `51339343888`). The measurement includes first-execution page-cache warming of a freshly linked binary, which is not what `NFR-012` (in-app init) measures. Proposed follow-up `TASK-028`: warm-up run + measured run (min-of-2) while keeping the 800 ms budget.
- **Spec impact:** none (implements approved `CR-007` item 2; publish step still gated).
