---
tier: 4
role: coding-standards
depends-on: foundation/brief.md · architecture/system_design.md
feeds-into: all code generation
owner: human-owned
scope: global — applies to all generated and human-written code
updated: 2026-12-18
---

# Coding standards (Pure Rust Real-Time Audio Workspace)

> AI instruction: Check this file before generating any code. Match every Rust naming convention, module structure, real-time safety rule, and formatting rule exactly. This file takes precedence over default preferences.

---

## Language and runtime

| Setting | Value |
|---------|-------|
| Language | Rust (Edition `2021` / `2024`, MSRV `1.87+`) |
| Target triple | `x86_64-pc-windows-msvc` |
| Workspace layout | 5 crates under `crates/` (`noisex-dsp`, `noisex-audio`, `noisex-core`, `noisex-app`, `noisex-cli`) |
| Unsafe policy | `#![forbid(unsafe_code)]` in `noisex-dsp`, `noisex-core`, `noisex-app`, `noisex-cli`; `#![deny(unsafe_op_in_unsafe_fn)]` in `noisex-audio` (`mmcss.rs` only) |
| Release profile | `lto = "thin"`, `codegen-units = 1`, `opt-level = 3`, `panic = "abort"` (for deterministic SIMD DSP speed and small `.exe`) |

---

## Naming conventions

| Thing | Convention | Example |
|-------|-----------|---------|
| Crate folders & names | `kebab-case` (`snake_case` in Rust imports) | `crates/noisex-dsp` (`use noisex_dsp::DspChain;`) |
| Rust source files | `snake_case` | `adaptive_resampler.rs`, `routing_validator.rs` |
| Structs, Enums, Traits | `PascalCase` | `AudioPipeline`, `DenoiserProfile`, `DenoiserStage` |
| Enum variants | `PascalCase` | `PipelineMode::OutboundOnly`, `DenoiserProfile::Max` |
| Functions & methods | `snake_case` | `process_frame_48k()`, `read_telemetry_snapshot()` |
| Constants & Atomics | `SCREAMING_SNAKE_CASE` | `INTERNAL_DSP_SAMPLE_RATE_HZ`, `DEFAULT_GATE_DBFS` |
| Config TOML keys | `snake_case` | `suppression_strength`, `vad_gate_threshold_dbfs` |
| Integration test files | `snake_case` under `crates/<crate>/tests/` | `drift_stability.rs`, `realtime_no_alloc.rs` |

---

## Import order

Group `use` statements into 3 blocks separated by a single blank line (enforced by `rustfmt`):

```rust
// 1. Standard / core library
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::path::Path;

// 2. External third-party crates
use rtrb::{Consumer, Producer};
use thiserror::Error;

// 3. Workspace sibling crates and local crate modules
use noisex_dsp::{DenoiserProfile, DspChain};
use crate::routing::RoutingValidator;
```

---

## Formatting & Linting

**Tools:** `rustfmt` (`cargo fmt`) + `clippy` (`cargo clippy --workspace --all-targets -- -D warnings`) + `cargo-deny` (`deny.toml`).

| Rule | Value |
|------|-------|
| Indent | 4 spaces (standard Rust) |
| Max line width | `100` chars (`rustfmt.toml`) |
| Warnings policy | Zero warnings allowed (`-D warnings` in CI) |
| Disallowed types (`clippy.toml`) | `std::net::TcpStream`, `std::net::TcpListener`, `std::net::UdpSocket` (`NFR-007`) |

---

## Real-Time Audio & Rust Safety Rules

1. **Zero Allocations on Hot Path (`DR-005`):** Inside `DspChain::process_frame`, `DenoiserStage::process_frame_48k`, `AdaptiveResampler::process`, and `cpal` stream callbacks:
   - Never construct `Vec`, `Box`, `String`, `Arc`, or call `.collect()` / `format!()`.
   - Pre-allocate all FFT/ONNX/resampler scratch buffers inside `new()` / `prepare()` before spawning the audio thread.
2. **Zero Blocking Locks on Hot Path (`DR-005`):**
   - Never touch `std::sync::Mutex`, `RwLock`, `Condvar`, `println!`, `eprintln!`, or `tracing::*!` inside real-time callbacks.
   - Use `rtrb` SPSC ring buffers for sample slices and `AtomicU32` (`f32::to_bits` / `f32::from_bits`) / `AtomicBool` for live knobs and meters.
3. **No Panics in Runtime Paths:**
   - Never call `.unwrap()` or `.expect()` on runtime user inputs, TOML config, WAV files, or audio driver results. Propagate typed errors via `Result<T, EngineError>` (`thiserror`).
   - Use bounded slice indexing (`get` / fixed-size array references `&mut [f32; 480]`) and sanitize floats against `NaN`/`Inf`/denormals (`DR-007`).

---

## Function & Module Hygiene

- Keep functions focused (`≤ 60` lines; extract pure helpers for math/validation).
- Document every `pub` trait, struct, enum, and calculation function (`CR-001`..`CR-005`) with `///` rustdoc comments citing the governed spec rule (`DR-NNN` / `CR-NNN`).
- Tag deferred work with `// NOTE(ISSUE-NNN): ...` referencing `state/known_issues.md` (avoid raw `T-O-D-O` strings that trigger spec placeholder linters).

---

## Git conventions

**Task worktree branches:** `agent/<session-id>` and atomic claim refs `claim/TASK-NNN` per `.specs/coordination/protocol.md`.

**Commit message format:**
```text
<type>(<crate>): <short imperative summary>

Refs: TASK-NNN, US-NNN, DR-NNN
```
**Types:** `feat` · `fix` · `refactor` · `test` · `docs` · `chore` · `perf`

---

## What the AI must never generate

- `unsafe` blocks anywhere outside `crates/noisex-audio/src/mmcss.rs` (unless explicitly approved by an ADR for `IAudioClient3` after `SPK-002`)
- Heap allocations, `Mutex::lock()`, `println!`, or `tracing::info!` inside `cpal` callbacks or DSP frame loops (`DR-005`)
- Any network/HTTP/socket code or live-audio WAV disk dump inside `noisex-app` / `noisex-core` (`DR-006`)
- `.unwrap()` on `cpal`, `toml`, `hound`, or filesystem `Result` values in production code
- Hardcoded UI RGB colors outside `crates/noisex-app/src/theme.rs`
