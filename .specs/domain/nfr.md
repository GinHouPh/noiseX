---
tier: 1
role: non-functional-requirements
depends-on: foundation/brief.md · domain/capabilities.md · foundation/research.md
feeds-into: architecture/system_design.md · architecture/security_model.md · implementation/testing_strategy.md · implementation/infrastructure.md · operations/release_plan.md
owner: AI-generated in P3 · human-reviewed
sync-rule: If a target changes, re-check system_design.md quality decisions and testing_strategy.md non-functional tests.
updated: 2026-12-18
---

# Non-functional requirements

> AI instruction: Every requirement here has a **number** and a **measurement method**. "Fast", "secure" and "scalable" are not requirements; the ambiguity linter (`agents/plan_validation.md` §3) rejects them. Each NFR is verified by a named test or check in `implementation/testing_strategy.md` and is part of the release scorecard.

---

## Performance and capacity

`noiseX` is a single-user local Windows real-time desktop audio engine. Its capacity envelope is bounded by concurrent local audio channels (`1` TX mono channel + up to `2` RX stereo channels + `1` temporary `Mic Monitor` tee = max `3` concurrent 48 kHz neural DSP channels).

| Metric | Target | Measured by |
|---|---|---|
| Concurrent DSP channels (peak) | 3 channels @ 48 kHz (`TX` mono + `RX` `DualStereo`) | `noisex-cli bench --channels 3` |
| End-to-end added pipeline latency | ≤ 25.0 ms (`Eco`) · ≤ 35.0 ms (`Max`) at 48 kHz WASAPI low-latency | `CR-005` telemetry + loopback impulse latency test |
| Single-channel CPU Real-Time Factor (RTF) | ≤ 0.05 (`Eco`) · ≤ 0.20 (`Max`) on x86_64 desktop CPU (`--release`) | `noisex-cli bench` |
| Process working-set memory (RAM) | < 80 MB under active `Bidirectional` + `Max` + `DualStereo` | Windows `GetProcessMemoryInfo` / soak monitor |
| Minimized-to-tray UI GPU / repaint rate | 0 UI frame repaints/sec (0% GPU usage) while window is hidden | `eframe` repaint counter assertion & Windows Task Manager |
| Cold startup time to interactive GUI / tray | < 800 ms on Windows 10/11 SSD | Startup timer log & integration smoke test |
| Release binary size | < 25 MB single `.exe` (including embedded `Eco` & `Max` weights) | CI release artifact size check |

## Availability and reliability (SLOs)

| Objective | Target | Measured by |
|---|---|---|
| Continuous call glitch-free stability | 0 unrecovered XRuns and drift within ±2.0 ms over 60-minute dual-stream soak | 60-minute automated simulated-drift & loopback soak test |
| Hot-plug disconnect detection time | ≤ 250 ms from stream invalidation to `degraded_device_lost` status | Simulated stream-error fault injection test |
| Hot-plug automatic recovery time (RTO) | ≤ 3.0 seconds from endpoint re-enumeration to `running` audio | Reconnect state-machine integration test |
| Configuration recovery point (RPO) | ≤ 500 ms debounce window via atomic temp-file write + rename | Corrupt/crash config persistence unit test |

## Security and privacy

- **Zero network egress (`NFR-007`):** `0` outbound or inbound TCP/UDP sockets opened at any point in `noisex-app`, `noisex-core`, `noisex-audio`, or `noisex-dsp`.
- **Zero live-call disk recording (`NFR-007`):** `0` PCM audio bytes written to disk during `noisex-app` runtime; ring-buffer capacity holds `< 150 ms` of transient audio in volatile RAM.
- Full threat model and controls are specified in `architecture/security_model.md`.

## Accessibility

- **Contrast & legibility (`NFR-010`):** All text, active status badges, and meter labels in `eframe`/`egui` meet WCAG 2.2 AA contrast ratio `≥ 4.5:1` (large text/icons `≥ 3.0:1`), and status is never conveyed by color alone (every status indicator pairs color + icon/text label such as `Running`, `Bypassed`, `Device Lost`).
- **Keyboard navigation:** 100% of interactive GUI controls (Pipeline Mode selector, device dropdowns, Profile toggle, Suppression Strength slider, Bypass switch, `"Test Mic"` button, Advanced Drawer) are reachable and operable via `Tab`, `Shift+Tab`, `Arrow` keys, `Space`/`Enter`, and `Esc`.
- **UI scaling:** Clean rendering across Windows DPI scale factors `100%`, `125%`, `150%`, and `200%`.

## Localization

- **MVP Locale:** English (`en-US`) UI strings centralized in `noisex-app::ui::strings` constants (no scattered hardcoded literals across widget draw loops) so R2+ localization requires no widget refactoring. Numbers and metrics use deterministic ASCII decimal formatting (`ms`, `dB`, `%`).

## Compliance

- **Call Privacy:** Volatile-only audio buffer processing (`DR-006`) avoids call-recording retention liabilities.
- **Open-Source & SDK Licensing:** 100% permissive runtime dependency tree enforced by `cargo deny check licenses` (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `Unicode-3.0`); proprietary Steinberg ASIO SDK headers excluded from repository and gated behind `--features asio` (`CPAL_ASIO_DIR`).

## Reporting and analytics

No cloud telemetry exists. Local real-time diagnostics are exposed in-app and via CLI:

| Report or metric | Audience | Source data | Refresh |
|---|---|---|---|
| Live I/O & Attenuation dB Meters | Voice Call User | Lock-free atomic `AtomicU32` (`CR-002`) | 60 Hz (only when GUI visible) |
| Pipeline Diagnostics (`latency_ms`, `rtf`, `drift_ppm`, `xrun_count`) | Power Audio User | `PipelineTelemetry` atomics | 10 Hz (only when GUI visible) |
| Offline Benchmark Report (JSON / stdout table) | Power Audio User / CI | `noisex-cli bench` & `noisex-cli process` | On CLI invocation |

## Usability and maintainability

- **First-time self-test usability:** Activating `Mic Monitor` (`"Hear Myself"`) requires `≤ 2` clicks from initial launch (`OBJ-005`).
- **Code health gates (`NFR-012`):** `cargo clippy --workspace --all-targets -- -D warnings` (`0` warnings), `cargo fmt --all -- --check`, and `bash .specs/tools/specs.sh check --strict` enforced on every task before merge.

---

## Requirements list

### NFR-001: End-to-End Voice Pipeline Latency Budget
Category: performance
Requirement: Added end-to-end pipeline latency (`CR-005`) at 48 kHz WASAPI Shared Low-Latency must be `≤ 25.0 ms` in `Eco` profile (`23.0 ms` nominal) and `≤ 35.0 ms` in `Max` profile (`33.0 ms` nominal).
Measured by: `noisex-cli bench` latency budget check and live WASAPI loopback latency test (`SPK-002`).
Priority: must
Applies to: `CAP-001`, `CAP-002`, `CAP-006`
Verified in: `crates/noisex-cli/tests/bench_rtf.rs`

### NFR-002: Zero-XRun Clock-Drift Soak Stability
Category: reliability
Requirement: Under `±150 ppm` clock skew between input and output streams, the Adaptive Resampler (`CR-004`) must maintain ring-buffer fill within `±2.0 ms` of target midpoint with `0` unrecovered XRuns over a `60`-minute continuous dual-pipeline run (and a fast `10x` accelerated deterministic drift unit test in CI).
Measured by: Accelerated drift simulation test in CI + 60-minute live soak test before Gate G4.
Priority: must
Applies to: `CAP-002`, `noisex-audio`
Verified in: `crates/noisex-audio/tests/drift_stability.rs`

### NFR-003: Voice Noise Suppression Quality & Signal Integrity
Category: performance
Requirement: On the reference 48 kHz noisy speech WAV fixture suite (stationary fan + transient keyboard typing), both `Eco` and `Max` profiles at `100%` Suppression Strength must achieve `≥ 18.0 dB` noise floor attenuation during non-speech segments, `0` `NaN`/`Inf` samples, and peak output `≤ -0.1 dBFS`.
Measured by: `noisex-cli process` automated assertion test on `tests/fixtures/*.wav`.
Priority: must
Applies to: `CAP-001`, `CAP-006`, `noisex-dsp`
Verified in: `crates/noisex-dsp/tests/snr_quality.rs`

### NFR-004: CPU Real-Time Factor (RTF) Efficiency
Category: performance
Requirement: Single-channel 48 kHz processing RTF in `--release` builds must be `≤ 0.05` (`≤ 5%` of real-time duration) for `Eco` and `≤ 0.20` (`≤ 20%` of real-time duration) for `Max`, ensuring 3 concurrent channels (`TX` + `DualStereo` `RX`) consume `< 60%` of a single CPU core.
Measured by: `noisex-cli bench --profile eco` and `noisex-cli bench --profile max`.
Priority: must
Applies to: `CAP-001`, `CAP-002`, `CAP-006`
Verified in: `crates/noisex-cli/tests/bench_rtf.rs`

### NFR-005: Memory Footprint & Hidden-Tray Zero GPU Load
Category: performance
Requirement: Steady-state process working-set RAM must stay `< 80 MB` across all Pipeline Modes, and closing the GUI window to the System Tray Controller must drop `eframe` UI repaints to `0` frames/sec (`0%` GPU load).
Measured by: Memory watermark test + UI hidden-viewport repaint counter test.
Priority: must
Applies to: `CAP-005`, `noisex-app`, `noisex-core`
Verified in: `crates/noisex-app/tests/tray_idle_and_mem.rs`

### NFR-006: Hard Real-Time Callback Allocation & Lock Freedom
Category: reliability
Requirement: `0` heap allocations/deallocations and `0` blocking mutex acquisitions may occur inside `DspChain::process_frame` and `AdaptiveResampler::process_chunk` after pipeline initialization (`DR-005`).
Measured by: Deterministic allocation-counting custom global allocator test (`assert_no_alloc`) executing 10,000 frames across `Eco`, `Max`, strength changes, and Bypass toggles.
Priority: must
Applies to: `noisex-dsp`, `noisex-audio`
Verified in: `crates/noisex-dsp/tests/realtime_no_alloc.rs`

### NFR-007: Zero Network & Zero Live-Audio Disk Persistence
Category: privacy
Requirement: `noisex-app` and `noisex-core` open `0` network sockets and write `0` bytes of live PCM audio to disk (`DR-006`).
Measured by: `cargo tree` forbidden-crate audit (rejecting `reqwest`, `hyper`, `ureq`, `tokio::net`, `std::net` usage via Clippy `disallowed_types`/`disallowed_methods`) + filesystem sandbox test verifying only `config.toml` and structured text logs are written.
Priority: must
Applies to: Whole system
Verified in: `clippy.toml` + `crates/noisex-core/tests/privacy_fs_guard.rs`

### NFR-008: Device Hot-Plug Detection & Auto-Recovery Latency
Category: availability
Requirement: Stream disconnect errors transition the affected pipeline to `degraded_device_lost` within `≤ 250 ms` without affecting any sibling pipeline (`DR-009`), and endpoint reconnection restores `running` audio within `≤ 3.0 s`.
Measured by: Mock `AudioBackend` hot-unplug / replug integration test.
Priority: must
Applies to: `CAP-003`, `noisex-core`, `noisex-audio`
Verified in: `crates/noisex-core/tests/hotplug_recovery.rs`

### NFR-009: Atomic Configuration Durability & Corruption Recovery
Category: reliability
Requirement: Configuration edits persist within `500 ms` debounce via atomic write-temp-and-rename, and corrupted TOML files recover to safe defaults in `< 50 ms` while preserving `config.toml.bak`.
Measured by: Fault-injected corrupt TOML & interrupted-write unit tests.
Priority: must
Applies to: `CAP-005`, `noisex-core::config`
Verified in: `crates/noisex-core/tests/config_persistence.rs`

### NFR-010: Desktop UI Accessibility & DPI Scaling
Category: accessibility
Requirement: All `egui` theme tokens maintain `≥ 4.5:1` text contrast ratio, pair every status color with an explicit text/icon label, support 100% keyboard operation, and render without clipping at `420×560` logical px across `100%–200%` Windows DPI scaling.
Measured by: Automated contrast-ratio unit test on `ThemeTokens` + keyboard navigation UAT checklist.
Priority: must
Applies to: `CAP-005`, `noisex-app`
Verified in: `crates/noisex-app/tests/theme_accessibility.rs`

### NFR-011: Permissive Dependency & License Hygiene
Category: compliance
Requirement: 100% of Cargo dependencies in default and `--features asio` builds pass permissive license checks (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `ISC`, `Zlib`, `Unicode-3.0`) and `0` known critical RustSec advisories.
Measured by: `cargo deny check licenses advisories bans` in CI.
Priority: must
Applies to: Whole Cargo workspace
Verified in: `deny.toml` CI check

### NFR-012: Strict Static Analysis & Cold Startup
Category: maintainability
Requirement: Workspace compiles with `0` `clippy -D warnings` violations, `≥ 80%` line coverage on `noisex-dsp` and `noisex-core`, and `noisex-app` reaches tray/window initialization in `< 800 ms`.
Measured by: `cargo clippy`, `cargo llvm-cov`, and startup smoke test in CI.
Priority: must
Applies to: Whole Cargo workspace
Verified in: CI pipeline (`implementation/infrastructure.md`)
