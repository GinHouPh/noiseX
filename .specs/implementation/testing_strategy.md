---
tier: 4
role: testing-strategy
depends-on: domain/user_stories.md · contracts/api_contracts.md · domain/domain_rules.md · architecture/security_model.md
feeds-into: execution/tasks.md
owner: AI-generated
updated: 2026-12-18
---

# Testing strategy

> AI instruction: Every test file generated must follow the patterns here and trace directly to a User Story (`US-NNN`), Domain Rule (`DR-NNN` / `CR-NNN`), NFR (`NFR-NNN`), or Contract (`contracts/api_contracts.md`). Follow the **Test-First Rule**: write failing tests before implementing each task, and record failing-then-passing output in `state/completed/TASK-NNN.md`.

---

## Testing pyramid

| Layer | Type | Tool | Target coverage | What it tests |
|-------|------|------|----------------|---------------|
| Unit | Pure DSP math, calculations, config clamping, routing rules | `cargo test --lib` | `≥ 85%` line/branch on `noisex-dsp` & `noisex-core` | `DR-001`..`DR-008`, `CR-001`..`CR-005`, HPF/Gate/Limiter math, TOML sanitization |
| Real-Time Safety | Zero-alloc, `NaN`/denormal fuzzing, SNR & drift simulation | Custom `CountingAlloc` harness + synthetic PCM generators | 100% of DSP & resampler stages | `DR-005` (`0` heap allocs over 10,000 frames), `NFR-002` (`±150 ppm` drift), `NFR-003` (`≥ 18 dB` SNR) |
| Contract & Integration | `EngineController` + `MockAudioBackend` state machines | `cargo test --tests` | 100% of `EngineController` ops & `EngineErrorCode` variants | `WF-001`..`WF-004`, hot-plug recovery (`NFR-008`), `DR-009` fault isolation |
| E2E & CLI | End-to-end user flows (`FLOW-001`..`FLOW-005`) & release RTF budgets | `noisex-cli` binary tests + `EngineHandle` headless UI-state driver | All 10 Must stories (`US-001`..`US-010`) | WAV processing, `--json` CLI schema, `NFR-001` latency & `NFR-004` RTF budgets |
| Live Manual UAT | Physical Mic + VB-Cable + Discord/Teams/Zoom on Windows | Human Gate G4 UAT checklist (`operations/release_plan.md`) | Outbound, Inbound, Bidirectional & ASIO | Subjective speech naturalness and real call interoperability |

---

## Test file layout

```text
crates/
├── noisex-dsp/tests/
│   ├── realtime_no_alloc.rs                        # DR-005 / NFR-006 zero-allocation proof
│   ├── snr_quality.rs                              # US-001 / NFR-003 >= 18 dB attenuation & 0 clipping
│   └── nan_and_denormal_guard.rs                   # US-002 / DR-007 / T-003 filter & limiter safety
├── noisex-audio/tests/
│   ├── drift_stability.rs                          # US-003 / CR-004 / NFR-002 +-150 ppm zero-XRun test
│   └── virtual_cable_detection.rs                  # US-005 VB-Cable / VAC / Voicemeeter heuristic tests
├── noisex-core/tests/
│   ├── routing_validator.rs                        # US-006 / DR-001..DR-003 loop & multi-ASIO guards
│   ├── config_persistence.rs                       # US-009 / WF-004 / NFR-009 atomic save & .bak recovery
│   ├── hotplug_recovery.rs                         # US-007 / DR-009 / NFR-008 <=250ms detect, <=3s resume
│   ├── privacy_fs_guard.rs                         # DR-006 / NFR-007 / T-001 sandbox file audit
│   ├── e2e_flow001_outbound_onboarding_and_monitor.rs
│   ├── e2e_flow002_bidirectional_and_loop_guard.rs
│   ├── e2e_flow003_asio_hybrid_and_dual_stereo.rs
│   └── e2e_flow004_hotplug_and_tray_lifecycle.rs
├── noisex-app/tests/
│   ├── theme_accessibility.rs                      # NFR-010 WCAG >= 4.5:1 token contrast verification
│   └── tray_idle_and_mem.rs                        # US-009 / NFR-005 hidden-window 0-repaint & <80MB RAM
└── noisex-cli/tests/
    ├── e2e_flow005_cli_commands.rs                 # US-010 devices, process, bench CLI exit codes & JSON
    └── bench_rtf.rs                                # NFR-001 & NFR-004 release performance gate
```

---

## Core Rust test patterns

### 1. Deterministic Zero-Allocation Real-Time Proof (`DR-005`, `NFR-006`)
Each real-time test binary uses its own `#[global_allocator]` wrapper counting `alloc`/`dealloc` calls on the current thread while `ALLOC_GUARD_ACTIVE` thread-local is `true`:

```rust
#[test]
fn test_dr005_zero_heap_alloc_on_dsp_hot_path() {
    let params = Arc::new(AtomicDspParams::default());
    let mut chain = DspChain::new(Arc::clone(&params)); // Pre-allocation allowed here
    let mut frame = [0.05_f32; 480];

    let allocs = count_thread_allocations(|| {
        for step in 0..10_000 {
            if step == 2_500 { params.profile_is_max.store(true, Ordering::Relaxed); }
            if step == 5_000 { params.strength.store(0.45); }
            if step == 7_500 { params.bypass.store(true, Ordering::Relaxed); }
            chain.process_frame_48k(&mut frame);
        }
    });
    assert_eq!(allocs, 0, "DR-005 violated: real-time DSP loop allocated on heap");
}
```

### 2. What to Mock vs. Never Mock
- **Mock via `MockAudioBackend`:** Physical Windows Audio Endpoints, VB-Cable endpoints, `±150 ppm` clock skew timing, and USB hot-unplug events (so CI runs 100% deterministically on headless `windows-latest` VMs without physical microphones).
- **Never mock:** `DspChain`, `nnnoiseless`, `DeepFilterNet3` `tract-onnx` inference, `AdaptiveResampler` (`rubato`), `rtrb` SPSC ring buffers, `RoutingValidator`, or `ConfigStore` (use real `tempfile::TempDir`).

---

## Domain rule test matrix

Every domain rule in `domain/domain_rules.md` has a dedicated automated test:

| Rule | Test file | Test name | Status |
|------|-----------|-----------|--------|
| `DR-001` | `crates/noisex-core/tests/routing_validator.rs` | `test_dr001_blocks_single_cable_bidirectional` | todo |
| `DR-002` | `crates/noisex-core/tests/routing_validator.rs` | `test_dr002_blocks_self_and_monitor_loopback` | todo |
| `DR-003` | `crates/noisex-core/tests/routing_validator.rs` | `test_dr003_blocks_two_distinct_asio_drivers` | todo |
| `DR-004` | `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs` | `test_dr004_mic_monitor_auto_off_on_hide_and_timeout` | todo |
| `DR-005` | `crates/noisex-dsp/tests/realtime_no_alloc.rs` | `test_dr005_zero_heap_alloc_on_dsp_hot_path` | todo |
| `DR-006` | `crates/noisex-core/tests/privacy_fs_guard.rs` | `test_dr006_no_network_or_wav_writes_in_engine_core` | todo |
| `DR-007` | `crates/noisex-dsp/tests/nan_and_denormal_guard.rs` | `test_dr007_parameter_clamping_denormal_and_nan_protection` | todo |
| `DR-008` | `crates/noisex-app/tests/tray_idle_and_mem.rs` | `test_dr008_second_instance_exits_cleanly` | todo |
| `DR-009` | `crates/noisex-core/tests/hotplug_recovery.rs` | `test_dr009_rx_fault_does_not_interrupt_tx` | todo |
| `CR-001`..`CR-005` | `crates/noisex-dsp/src/metrics.rs` & `noisex-audio/tests/drift_stability.rs` | `test_cr001_through_cr005_formulas` | todo |

---

## Test data & synthetic audio fixtures

- **Deterministic synthetic WAV fixtures (`tests/fixtures/`):** Generated reproducibly by a small pure-Rust fixture helper (or committed `< 500 KB` 48 kHz & 44.1 kHz WAV clips combining harmonic speech-band formants / clean public-domain LibriSpeech utterance + stationary pink fan noise + sharp transient keyboard click bursts) — zero personal user recordings.
- **Cleanup:** All filesystem tests create an isolated `tempfile::TempDir` that auto-deletes on drop.

## Contract tests

- Every `EngineController` method and `EngineErrorCode` in `contracts/api_contracts.md` is exercised against `MockAudioBackend`.
- Every `noisex-cli` subcommand (`devices`, `process`, `bench`) is tested for exit code `0`, `1`, and `2`, and `--json` output is deserialized against strict `serde` contract structs.

## Non-functional tests

| Type | Target (from `domain/nfr.md`) | Tool / Command | When run |
|---|---|---|---|
| Latency & CPU RTF (`NFR-001`, `NFR-004`) | `≤ 25/35 ms` · `RTF ≤ 0.05/0.20` | `cargo run --release -p noisex-cli -- bench --profile both --assert-budgets` (`crates/noisex-cli/tests/bench_rtf.rs`) | Every CI run & before Gate G4 |
| Drift stability (`NFR-002`) | `±2.0 ms` bound, `0` XRuns @ `±150 ppm` | `cargo test -p noisex-audio --test drift_stability` (+ 60-min soak at release) | Every CI run & release |
| Voice SNR & Signal Integrity (`NFR-003`) | `≥ 18.0 dB` noise floor attenuation, `0` NaNs, peak `≤ -0.1 dBFS` | `cargo test -p noisex-dsp --test snr_quality` | Every CI run |
| RAM & Hidden GPU (`NFR-005`) | `< 80 MB` RAM · `0` hidden repaints | `cargo test -p noisex-app --test tray_idle_and_mem` | Every CI run |
| Real-time zero-alloc (`NFR-006`) | `0` allocations across 10,000 frames | `cargo test -p noisex-dsp --test realtime_no_alloc` | Every CI run |
| Privacy & Supply Chain (`NFR-007`, `NFR-011`) | `0` network crates · `0` live audio disk writes · permissive licenses | `cargo clippy -D warnings` + `cargo test -p noisex-core --test privacy_fs_guard` + `cargo deny check` | Every CI run |
| Hot-plug resilience (`NFR-008`) | `≤ 250 ms` disconnect detection · `≤ 3.0 s` auto-reconnect | `cargo test -p noisex-core --test hotplug_recovery` | Every CI run |
| Atomic config durability (`NFR-009`) | `500 ms` debounce · `< 50 ms` corrupt `.bak` recovery | `cargo test -p noisex-core --test config_persistence` | Every CI run |
| Accessibility (`NFR-010`) | WCAG `≥ 4.5:1` token contrast & keyboard navigation | `cargo test -p noisex-app --test theme_accessibility` + UAT checklist | Per UI task & CI |
| Maintainability & Startup (`NFR-012`) | `0` Clippy warnings · `≥ 80%` `dsp`/`core` coverage · `< 800 ms` cold boot | `cargo clippy -D warnings` + `cargo llvm-cov --workspace` + startup smoke test | Every CI run |

## Flaky tests & Test-first rule

- **Zero sleep-based timing flakiness:** Timer-driven behaviors (`60 s` `Mic Monitor` timeout, `2 s` hot-plug poll, `500 ms` config debounce) accept an injected monotonic clock / tick step method (`EngineController::advance_clock(Duration)`) in deterministic tests rather than sleeping real wall-clock seconds.
- **Test-first rule:** Write each task's `Tests first` cases, verify they fail, implement within `INCLUDED` scope until green, and record evidence in `state/completed/TASK-NNN.md`.
