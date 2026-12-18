---
tier: 4
role: backend-implementation-guide
depends-on: architecture/system_design.md · contracts/api_contracts.md · contracts/database_schema.md · architecture/security_model.md · domain/domain_rules.md
feeds-into: execution/tasks.md · implementation/testing_strategy.md
owner: AI-generated · human-approved
updated: 2026-12-18
---

# Core, DSP & Audio Engine Implementation Guide

> AI instruction: Generate all `noisex-dsp`, `noisex-audio`, `noisex-core`, and `noisex-cli` code to match the patterns in this file. Do not introduce new threading or locking patterns without appending an ADR to `state/decisions_log.md`. If this guide conflicts with `contracts/api_contracts.md` or `contracts/database_schema.md`, the contract file wins.

---

## Workspace folder structure

```text
Cargo.toml                          # Workspace root + shared [workspace.dependencies]
clippy.toml                         # Disallowed network types (NFR-007)
deny.toml                           # Permissive licenses & crate bans (NFR-011)
crates/
├── noisex-dsp/                     # #![forbid(unsafe_code)] — zero OS/UI dependencies
│   ├── build.rs                    # SHA-256 verification of embedded DFNet3 ONNX weights (T-004)
│   └── src/
│       ├── lib.rs                  # Public exports: DspChain, DenoiserProfile, AudioMetrics
│       ├── chain.rs                # 48 kHz Hybrid DSP Chain (HPF -> Denoiser+CR-003 -> Gate -> Limiter)
│       ├── denoiser.rs             # DenoiserStage trait + Eco (nnnoiseless) & Max (tract-onnx DFNet3)
│       ├── dfnet3.rs               # Pure-Rust STFT/ERB + pre-allocated tract-onnx runnable plans
│       ├── filters.rs              # 80 Hz biquad HPF, VAD Noise Gate, Soft Limiter, denormal flush (DR-007)
│       └── metrics.rs              # CR-001 downmix & CR-002 dBFS RMS/peak/attenuation math
├── noisex-audio/                   # Windows audio I/O, SPSC rings, AdaptiveResampler, MMCSS
│   └── src/
│       ├── lib.rs
│       ├── backend.rs              # AudioBackend trait, AudioEndpointInfo, Virtual Cable detector
│       ├── cpal_backend.rs         # WASAPI + #[cfg(feature = "asio")] ASIO stream builders
│       ├── resampler.rs            # rubato AdaptiveResampler + CR-004 PI clock-drift controller
│       ├── ring.rs                 # rtrb SpscAudioRing wrapper + atomic XRun tracking
│       ├── mmcss.rs                # Sole audited unsafe Win32 AvSetMmThreadCharacteristicsW RAII guard
│       └── mock.rs                 # Deterministic MockAudioBackend (clock skew & hot-unplug simulator)
├── noisex-core/                    # #![forbid(unsafe_code)] — Orchestration & persistence
│   └── src/
│       ├── lib.rs
│       ├── engine.rs               # EngineController, EngineHandle, WF-001/WF-003 supervisor loop
│       ├── pipeline.rs             # AudioPipeline (spawns MMCSS worker, owns streams, CR-005 latency)
│       ├── monitor.rs              # MicMonitorController (WF-002, DR-004 60s & hide auto-off)
│       ├── routing.rs              # RoutingValidator (Feedback Loop Guard DR-001..DR-003)
│       ├── telemetry.rs            # Wait-free AtomicDspParams & AtomicPipelineTelemetry
│       ├── config.rs               # ConfigStore (%APPDATA%\noiseX\config.toml, WF-004, DR-007)
│       └── error.rs                # EngineError & EngineErrorCode (thiserror)
└── noisex-cli/                     # #![forbid(unsafe_code)] — Headless CLI binary
    └── src/
        └── main.rs                 # clap subcommands: devices, process, bench
```

---

## Layer responsibilities

| Crate | What it does | What it must NOT do |
|-------|-------------|---------------------|
| `noisex-dsp` | Fixed `480`-sample (`10 ms` @ `48 kHz`) zero-alloc DSP processing, neural inference, and level math | Allocate on `process_frame`, spawn threads, read files, touch `cpal` or Win32 |
| `noisex-audio` | Enumerate endpoints, run `cpal` callbacks into `rtrb` rings, run `rubato` PI drift resampler, set MMCSS priority | Read `config.toml`, enforce UI state, or run neural network inference directly |
| `noisex-core` | Validate `DR-001`..`DR-004` & `DR-009`, manage `AudioPipeline` & `MicMonitor` lifecycles, expose `EngineHandle`, persist `config.toml` | Render `egui` widgets or perform blocking calls on audio threads |
| `noisex-cli` | Parse CLI flags, stream WAV files in `4096`-frame chunks through `AdaptiveResampler` + `DspChain`, assert NFR budgets | Duplicate DSP math or loop-guard rules |

---

## Core Rust patterns

### 1. Wait-Free Atomic Float Parameter & Telemetry Pattern (`DR-005`)
```rust
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[derive(Debug)]
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    pub const fn new(val: f32) -> Self {
        Self(AtomicU32::new(val.to_bits()))
    }
    #[inline]
    pub fn store(&self, val: f32) {
        self.0.store(val.to_bits(), Ordering::Relaxed);
    }
    #[inline]
    pub fn load(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

pub struct AtomicDspParams {
    pub profile_is_max: AtomicBool,
    pub bypass: AtomicBool,
    pub strength: AtomicF32,
    pub hpf_enabled: AtomicBool,
    pub hpf_cutoff_hz: AtomicF32,
    pub vad_gate_enabled: AtomicBool,
    pub vad_gate_threshold_dbfs: AtomicF32,
    pub limiter_ceiling_dbfs: AtomicF32,
}
```

### 2. Zero-Allocation `DenoiserStage` & `DspChain` Pattern (`ADR-003`, `DR-005`, `DR-007`)
```rust
pub const FRAME_SAMPLES_48K: usize = 480; // 10 ms @ 48,000 Hz

pub trait DenoiserStage: Send {
    /// Processes exactly 480 mono 48 kHz normalized f32 samples in-place with zero heap allocations.
    /// Returns voice activity probability in [0.0, 1.0].
    fn process_frame_48k(&mut self, frame: &mut [f32; FRAME_SAMPLES_48K]) -> f32;

    /// Exact algorithmic lookahead delay in 48 kHz samples for CR-003 dry alignment.
    fn latency_samples(&self) -> usize;

    /// Clears internal recurrent / overlap-add buffers on stream restart or profile switch.
    fn reset(&mut self);
}
```

### 3. Domain Rule Enforcement Before Any Stream Mutation (`noisex-core::routing`)
```rust
pub fn validate_active_topology(
    config: &AppConfig,
    monitor_active: bool,
    endpoints: &[AudioEndpointInfo],
) -> Result<RoutingValidation, EngineError> {
    // 1. Check required devices exist for config.pipeline_mode (ERR_MISSING_DEVICE)
    // 2. Enforce DR-001: TX virtual_cable_group_key != RX virtual_cable_group_key in Bidirectional
    // 3. Enforce DR-002: Input cable group != Output cable group, and Mic Monitor != active capture cable
    // 4. Enforce DR-003: Distinct active Asio device_ids.len() <= 1
    Ok(RoutingValidation::Valid)
}
```

### 4. Audited RAII Win32 MMCSS Guard (`crates/noisex-audio/src/mmcss.rs`)
```rust
pub struct MmcssGuard {
    handle: Option<windows::Win32::Foundation::HANDLE>,
}

impl MmcssGuard {
    pub fn enter_pro_audio() -> Self {
        let mut task_index = 0u32;
        // SAFETY: Passing a static null-terminated UTF-16 literal "Pro Audio" and valid local u32 pointer.
        let res = unsafe {
            windows::Win32::System::Threading::AvSetMmThreadCharacteristicsW(
                windows::core::w!("Pro Audio"),
                &mut task_index,
            )
        };
        match res {
            Ok(h) if !h.is_invalid() => Self { handle: Some(h) },
            _ => {
                tracing::warn!("MMCSS Pro Audio registration unavailable; continuing on standard thread");
                Self { handle: None }
            }
        }
    }
}

impl Drop for MmcssGuard {
    fn drop(&mut self) {
        if let Some(h) = self.handle.take() {
            // SAFETY: Handle was returned by AvSetMmThreadCharacteristicsW on this worker thread.
            let _ = unsafe { windows::Win32::System::Threading::AvRevertMmThreadCharacteristics(h) };
        }
    }
}
```

---

## Error handling & Logging rules

- **Typed errors:** All library errors use `thiserror::Error` mapping cleanly to `EngineErrorCode` (`contracts/api_contracts.md`).
- **Logging:** Use `tracing` (`error!`, `warn!`, `info!`, `debug!`) initialized once in `noisex-app` / `noisex-cli` with `tracing_appender::non_blocking` rolling file writer (`%LOCALAPPDATA%\noiseX\logs\noisex.log`, max `3 × 5 MB`).
- **Real-time ban (`DR-005`):** Never invoke `tracing::*!` inside `cpal` callbacks or per-frame `DspChain` loops. Record counters atomically (`xrun_count`) and let `EngineController` log state transitions on its supervisor thread.
- **Privacy ban (`DR-006`):** Never log raw audio sample arrays.

---

## Configuration & Environment overrides

Access paths strictly through `noisex_core::config::ConfigPaths` (declaring every env var in `implementation/infrastructure.md`):
- Default config path: `%APPDATA%\noiseX\config.toml` (overridable in tests/portable mode via `NOISEX_CONFIG_PATH`).
- Default log dir: `%LOCALAPPDATA%\noiseX\logs` (overridable via `NOISEX_LOG_DIR`).
