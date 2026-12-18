---
tier: 4
role: infrastructure-and-deployment
depends-on: architecture/system_design.md · architecture/security_model.md · domain/nfr.md
feeds-into: execution/tasks.md · operations/runbook.md · README.md
owner: AI-generated · human-reviewed
updated: 2026-12-18
---

# Infrastructure, Build Commands & CI/CD

> AI instruction: The **Project commands** table below is the single source of truth for build, test, lint, benchmark, and run commands. Every task's `Verification target`, CI workflow, and `README.md` must use these exact commands.

---

## Project commands (single source of truth)

| Purpose | Command | Notes |
|---|---|---|
| Install / verify toolchain | `cargo fetch --locked` | Rust `1.87+` (`x86_64-pc-windows-msvc`); pulls pinned crates from `Cargo.lock` |
| Build (default WASAPI) | `cargo build --workspace` | Compiles all 5 crates (`noisex-dsp`, `noisex-audio`, `noisex-core`, `noisex-app`, `noisex-cli`) |
| Build (release + ASIO) | `cargo build --workspace --release --features noisex-audio/asio` | Requires `CPAL_ASIO_DIR` pointing to Steinberg ASIO SDK directory (`A-005`) |
| Lint / format check | `cargo fmt --all -- --check` | Standard `rustfmt` check (`0` diffs allowed) |
| Type / static analysis | `cargo clippy --workspace --all-targets -- -D warnings` | Enforces `0` warnings + `clippy.toml` banned `std::net` types (`NFR-007`, `NFR-012`) |
| Spec structural validation | `bash .specs/tools/specs.sh check --strict` | Validates `.specs/` coverage, task scopes, and dependency DAG |
| Unit & integration tests | `cargo test --workspace` | Runs all unit, domain-rule, no-alloc, drift, and mock hot-plug tests headlessly |
| End-to-end CLI & WAV tests | `cargo test -p noisex-cli --tests && cargo test -p noisex-core --tests` | Runs `FLOW-001`..`FLOW-005` E2E scenarios against `MockAudioBackend` & WAV fixtures |
| Performance & NFR budget gate | `cargo run --release -p noisex-cli -- bench --profile both --assert-budgets` | Asserts `NFR-001` (`≤ 25/35 ms` latency) and `NFR-004` (`RTF ≤ 0.05/0.20`) |
| Coverage | `cargo llvm-cov --workspace --summary-only` | Target `≥ 80%` line coverage on `noisex-dsp` and `noisex-core` (`NFR-012`) |
| Dependency & license scan | `cargo deny check advisories bans licenses sources` | Enforces permissive licenses & network-crate bans (`NFR-011`) |
| Secret scan | `git grep -nE "(PRIVATE KEY|API_KEY|SECRET_KEY)" -- ":(exclude).specs"` | Zero secrets exist in `noiseX`; CI also runs `gitleaks` if configured |
| Run desktop GUI locally | `cargo run --release -p noisex-app` | Launches `noiseX.exe` compact window + Windows system tray |
| Run CLI diagnostics locally | `cargo run --release -p noisex-cli -- devices` | Lists local Windows WASAPI/ASIO audio endpoints & virtual cables |
| Migrate (up / down) | `—` (Automatic in-app `AppConfig` TOML `schema_version` migration) | No external SQL database (`ADR-005`) |

---

## Distribution & Compute Model (Zero Cloud Services)

**Provider:** Local Windows 10/11 User Workstation (`$0/month` cloud runtime cost).
**CI/CD Runner:** GitHub Actions (`windows-2022` / `windows-latest` runner).

| Artifact / Resource | Used for | Environment |
|---------|---------|------|
| `noiseX.exe` (`target/release/noisex-app.exe`) | Standalone Windows desktop GUI & System Tray engine (`< 25 MB`) | End-user Windows 10/11 |
| `noisex-cli.exe` (`target/release/noisex-cli.exe`) | Headless WAV processor, RTF benchmark, and device inspector | Developer / CI / Power User |
| `THIRD_PARTY_NOTICES.md` | Bundled BSD-3 / MIT / Apache-2.0 open-source license attributions | Release ZIP bundle |
| GitHub Actions (`ci.yml`, `release.yml`) | Automated build, lint, test, RTF budget gate, and release ZIP packaging | All PRs & release tags |

---

## Environments

| Name | Purpose | Branch / Trigger | Storage paths |
|------|---------|--------|-------------|
| `development` | Local coding & live VB-Cable testing | `agent/*` worktrees | `%APPDATA%\noiseX\config.toml` (or `NOISEX_CONFIG_PATH`) |
| `ci-test` | Automated headless verification on `windows-latest` | Every push / PR to `main` | Isolated `tempfile::TempDir` per test |
| `release` | Optimised portable Windows `.zip` bundle (`noiseX-vX.Y.Z-win64.zip`) | Git tag `vX.Y.Z` (after Gate G4) | Standard `%APPDATA%\noiseX\` & `%LOCALAPPDATA%\noiseX\logs\` |

---

## Environment variable schema

> All optional overrides must be declared here; `noiseX` requires **zero** environment variables for normal end-user operation.

| Variable | Required in | Description | Default when unset |
|----------|------------|-------------|---------|
| `NOISEX_CONFIG_PATH` | Optional (dev/test) | Override full path to `config.toml` for portable or sandbox runs | `%APPDATA%\noiseX\config.toml` |
| `NOISEX_LOG_DIR` | Optional (dev/test) | Override rolling diagnostic log folder | `%LOCALAPPDATA%\noiseX\logs` |
| `NOISEX_LOG_LEVEL` | Optional (dev/support) | Tracing filter level (`error`, `warn`, `info`, `debug`) | `info` |
| `CPAL_ASIO_DIR` | Compile-time only (`--features asio`) | Path to local Steinberg ASIO SDK folder when building ASIO support | *(unset — default build uses WASAPI)* |

---

## CI/CD pipeline (`.github/workflows/ci.yml`)

**Platform:** GitHub Actions (`runs-on: windows-latest`)

```text
on: push to main / pull_request
──────────────────────────────────────────────────────────────────────
1. spec-validate  → bash .specs/tools/specs.sh check --strict
2. fmt-and-clippy → cargo fmt --all -- --check
                    cargo clippy --workspace --all-targets -- -D warnings
3. license-audit  → cargo deny check advisories bans licenses sources
4. unit-and-e2e   → cargo test --workspace
5. coverage-gate  → cargo llvm-cov --workspace --summary-only (assert >= 80% on noisex-dsp & noisex-core, NFR-012)
6. perf-budgets   → cargo run --release -p noisex-cli -- bench --profile both --assert-budgets
7. package-smoke  → cargo build --release -p noisex-app -p noisex-cli
                    verify binary size < 25 MB & cold startup smoke < 800 ms (NFR-012)
```

### Key CI rules
- Failing any of stages `1–7` blocks PR merge.
- No audio hardware is required on GitHub Actions `windows-latest`: live-stream lifecycle, clock-drift, and hot-plug tests run deterministically against `MockAudioBackend`, while `noisex-cli bench` and `snr_quality` run real `Eco` + `Max` DSP over committed WAV fixtures!

---

## Observability

| Aspect | Standard |
|---|---|
| Logging | Non-blocking `tracing-appender` rolling log (`%LOCALAPPDATA%\noiseX\logs\noisex.log`, max `3 × 5 MB`); never called on real-time audio threads (`DR-005`); zero PCM data (`DR-006`) |
| Live In-App Metrics | Wait-free `EngineTelemetrySnapshot` atomics: `input_rms_dbfs`, `output_rms_dbfs`, `attenuation_db`, `estimated_latency_ms`, `dsp_rtf`, `drift_ppm`, `xrun_count` (`DiagnosticsFooter` @ `10 Hz`) |
| Offline Metrics | `noisex-cli process --json` and `noisex-cli bench --json` |
| Health Check | `noisex-cli devices` + `noisex-cli bench --assert-budgets` (exit `0` = healthy engine & host) |

## Backup and recovery

| Item | Target |
|---|---|
| `config.toml` corruption protection | Automatic backup to `config.toml.bak` + factory default restore in `< 50 ms` (`WF-004`, `NFR-009`) |
| RPO / RTO | Config RPO `≤ 500 ms` debounce; USB hot-plug audio RTO `≤ 3.0 s` (`NFR-008`) |
| Restore rehearsal | Tested automatically in `crates/noisex-core/tests/config_persistence.rs` |

## Release and rollback

- **Versioning:** SemVer (`v1.0.0` for MVP after Gate G4).
- **Packaging:** Portable `noiseX-v1.0.0-x86_64-pc-windows-msvc.zip` containing `noiseX.exe`, `noisex-cli.exe`, `README.md` (with VB-Cable quickstart), and `THIRD_PARTY_NOTICES.md`.
- **Rollback:** Portable zero-registry v1.0 binary allows instant user rollback by running the previous `.zip` release; `AppConfig` `#[serde(default)]` forward/backward tolerance preserves `config.toml`.

## Cost

- **Monthly infrastructure / cloud / API running cost:** **$0.00 / month** (100% local execution, open-source toolchain).

---

## Workspace Manifests & Bootstrap Contract (`TASK-001` Reference)

`TASK-001` wires all `[workspace.dependencies]` across the 5 member `Cargo.toml` manifests upfront so `Cargo.lock` freezes cleanly without downstream tasks colliding on `Cargo.toml` / `Cargo.lock`:

### 1. Pinned `[workspace.dependencies]` (`Cargo.toml`)
- `biquad = "0.6"` (`noisex-dsp`)
- `nnnoiseless = { version = "0.5.2", default-features = false }` (`noisex-dsp`)
- `tract-onnx = "0.23.11"` (`noisex-dsp`)
- `tract-pulse = "0.23.11"` (`noisex-dsp`)
- `realfft = "3.5.1"` (`noisex-dsp`)
- `sha2 = "0.10"` (`noisex-dsp` `[build-dependencies]` for `T-004` weight verification)
- `cpal = { version = "0.18.2", features = ["realtime"] }` (`noisex-audio`; optional feature `asio = ["cpal/asio"]`)
- `rtrb = "0.4.1"` (`noisex-audio`)
- `rubato = "5.1.1"` (`noisex-audio`)
- `windows = { version = "0.101.0", features = ["Win32_Foundation", "Win32_System_Threading"] }` (`noisex-audio`, `noisex-app`)
- `serde = { version = "1.0", features = ["derive"] }` (`noisex-dsp`, `noisex-audio`, `noisex-core`, `noisex-cli`, `noisex-app`)
- `serde_json = "1.0"` (`noisex-cli`)
- `toml = "0.8"` (`noisex-core`)
- `dirs = "5.0"` (`noisex-core`)
- `thiserror = "2.0"` (`noisex-dsp`, `noisex-audio`, `noisex-core`)
- `tracing = "0.1"` (`noisex-audio`, `noisex-core`, `noisex-app`, `noisex-cli`)
- `tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }` (`noisex-app`, `noisex-cli`)
- `tracing-appender = "0.2"` (`noisex-app`, `noisex-cli`)
- `eframe = "0.38.1"` (`noisex-app`)
- `tray-icon = "0.28.0"` (`noisex-app`)
- `clap = { version = "4.5", features = ["derive"] }` (`noisex-cli`)
- `hound = "3.5.1"` (`noisex-cli`)
- `tempfile = "3.14"` (`[workspace.dependencies]` used in `[dev-dependencies]` of `noisex-core`, `noisex-cli`, `noisex-app`)

### 2. `clippy.toml` (`NFR-007` Zero-Network Enforcement)
```toml
disallowed-types = [
  { path = "std::net::TcpStream", reason = "DR-006 / NFR-007: noiseX is 100% offline; network sockets are forbidden" },
  { path = "std::net::TcpListener", reason = "DR-006 / NFR-007: noiseX is 100% offline; network listeners are forbidden" },
  { path = "std::net::UdpSocket", reason = "DR-006 / NFR-007: noiseX is 100% offline; UDP sockets are forbidden" },
]
```

### 3. `deny.toml` (`NFR-011` License & Supply-Chain Policy)
- `[licenses] allow = ["MIT", "Apache-2.0", "BSD-3-Clause", "BSD-2-Clause", "ISC", "Zlib", "Unicode-3.0", "MPL-2.0", "CC0-1.0"]`
- `[bans] deny = [{ name = "reqwest" }, { name = "hyper" }, { name = "ureq" }, { name = "tokio" }, { name = "deep_filter" }]`

### 4. `AGENTS.md` (Root Agent Entry Point)
Must instruct every AI coding session to:
1. Read `.specs/_index.md` and `.specs/state/current_state.md` first.
2. Follow `.specs/agents/planning_pipeline.md` in Plan mode or `.specs/agents/lifecycle.md` + `.specs/coordination/protocol.md` in Build mode.
3. Run only the canonical commands in `.specs/implementation/infrastructure.md` §Project commands and modify only paths inside the claimed task's `INCLUDED` scope boundary (`bash .specs/tools/specs.sh scope TASK-NNN`).
