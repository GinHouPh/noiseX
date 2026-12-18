---
tier: 2
role: auth-and-permissions
depends-on: architecture/system_design.md · domain/user_stories.md · domain/domain_rules.md
feeds-into: contracts/api_contracts.md · implementation/backend_guide.md · implementation/testing_strategy.md
owner: AI-generated · human-reviewed (mandatory)
updated: 2026-12-18
---

# Security model

> AI instruction: Every command/operation in `api_contracts.md` must reference an access rule defined here. `noiseX` is a **100% local, zero-network single-user Windows desktop application** (`DR-006`, `NFR-007`); security centers on OS user-session isolation, memory/FFI safety across Windows audio drivers, acoustic DoS prevention, input file/config sanitization, and supply-chain integrity.

---

## Authentication strategy

**Method:** Local Windows OS Interactive User Session (`LocalSession` — in-process Rust API & local CLI invoked under the logged-in Windows user SID).
**Provider:** Windows OS user token (no network listeners, no HTTP server, no cloud accounts, no JWT/cookies).
**Token storage:** Not applicable — zero network or multi-user authentication tokens exist.
**Token lifetime:** Bound to the local OS process lifetime (`noiseX.exe` / `noisex-cli.exe`).
**Single-instance isolation:** Named Win32 objects (`Local\noiseX_SingleInstance_v1`) are scoped strictly to the `Local\` session namespace (never `Global\`), preventing cross-session interference on multi-user Windows machines.

---

## User roles

Both stakeholder user personas run inside the local Windows user session; `Voice Call User` interacts with the primary compact GUI and System Tray Controller, while `Power Audio User` additionally accesses the Advanced Drawer and `noisex-cli`.

| Role | Description | How assigned |
|------|-------------|-------------|
| `Voice Call User` | Standard desktop caller operating primary pipeline routing, Denoiser Profile, Suppression Strength, Bypass, and Mic Monitor | Default interactive local user (`LocalSession`) |
| `Power Audio User` | Advanced user operating ASIO/WASAPI per-endpoint host settings, buffer sizes, RX Channel Mode, gate tuning, and `noisex-cli` | Interactive local user expanding Advanced Drawer or running `noisex-cli` (`LocalSession`) |

---

## Permission matrix

> ✅ allowed  ❌ forbidden  (Every operation in `contracts/api_contracts.md` appears below.)

| Resource / Command | Action (`EngineCommand` / CLI) | Voice Call User (`LocalSession`) | Power Audio User (`LocalSession`) | External Network / Remote Caller |
|----------|--------|----------|----------|----------|
| `AudioEndpoints` | `list_endpoints` / `refresh_endpoints` | ✅ | ✅ | ❌ (no network listener) |
| `EnginePipeline` | `start_engine` / `stop_engine` | ✅ | ✅ | ❌ |
| `EnginePipeline` | `set_pipeline_mode` (`OutboundOnly` / `InboundOnly` / `Bidirectional`) | ✅ | ✅ | ❌ |
| `EnginePipeline` | `set_pipeline_endpoints` (including per-endpoint Host & preferred buffer size) | ✅ | ✅ | ❌ |
| `EnginePipeline` | `set_bypass` | ✅ | ✅ | ❌ |
| `DspSettings` | `set_denoiser_profile` (`Eco` / `Max`) & `set_suppression_strength` | ✅ | ✅ | ❌ |
| `DspSettings` | `set_advanced_dsp` (HPF, VAD Gate, Limiter Ceiling, RX Channel Mode) | ✅ (via Advanced Drawer) | ✅ | ❌ |
| `MicMonitor` | `set_mic_monitor` (`on` / `off`) & `notify_ui_visibility` (`DR-004` visible-UI guard) | ✅ | ✅ | ❌ |
| `Telemetry` | `read_telemetry_snapshot` & `current_config` | ✅ | ✅ | ❌ |
| `ConfigStore` | `load_config` / `save_config` (`%APPDATA%\noiseX\config.toml`) | ✅ (own Windows `%APPDATA%` ACL) | ✅ | ❌ |
| `CliHarness` | `noisex-cli devices` / `process` / `bench` | ✅ | ✅ | ❌ |

---

## Ownership rules

- `%APPDATA%\noiseX\config.toml` and `%LOCALAPPDATA%\noiseX\logs\` reside inside the current Windows user's private profile directories protected by standard Windows NTFS per-user ACLs.
- Named Win32 synchronization primitives use `Local\` session prefix so another logged-in Windows account cannot signal or block the user's `noiseX` instance.

---

## Public endpoints

- **None.** `noiseX` binds **zero** TCP, UDP, named-pipe, or HTTP ports (`NFR-007`). All communication between `noisex-app` UI and `noisex-core` occurs via in-process Rust channels (`crossbeam` / `std::sync::mpsc` + atomics).

---

## Security requirements

### Input validation
- **`config.toml` deserialization:** Read size capped at `64 KB` before TOML parsing (prevents memory-exhaustion DoS from multi-gigabyte symlinked/corrupt files); all numeric fields sanitized via `DR-007` (`!is_nan()`, clamped ranges); device IDs capped at `512` UTF-8 bytes.
- **`noisex-cli` WAV input validation:** `hound::WavReader` validates RIFF headers; maximum offline input WAV size capped at `1 GB` (streaming chunked read of `4096` frames at a time—never loading entire WAV into RAM); non-finite float WAV samples sanitized to `0.0` before DSP (`DR-007`).
- **Path handling:** `noisex-cli process` opens user-supplied `--input` and `--output` paths directly without shell expansion; refuses `--input == --output` canonical path collision so input fixtures are never clobbered mid-stream.

### Rate limiting
| Operation group | Limit | Window | Action on exceed |
|---------------|-------|--------|-----------------|
| `save_config` disk writes | 2 writes | 1 second | `500 ms` trailing debounce coalesces slider drags into 1 atomic disk write |
| Hot-plug device reconnect poll | 1 poll | 2 seconds (max 5 min) | Stops polling after 150 attempts and transitions to `stopped` |
| Diagnostic log disk output | 15 MB total | Rolling 3 × 5 MB files | Oldest log rotated out; non-blocking channel drops excess debug lines |

### Data protection
- **Sensitive data:** Live voice PCM audio (`Restricted / Transient`). Never written to disk, crash dumps, or logs (`DR-006`).
- **Logging rule:** Never log raw or encoded PCM samples, full Windows user home paths if avoidable (redact `%USERPROFILE%` prefix in exported support logs), or environment variables unrelated to `NOISEX_*`.

### Network & CORS policy
- **Forbidden:** Zero HTTP servers, zero WebViews, zero CORS surfaces, zero outbound HTTP calls. Enforced via `clippy.toml` and `deny.toml`.

---

## Threat model (Standard: top threats)

| ID | Asset / entry point | Threat (STRIDE) | Likelihood | Impact | Mitigation | Verified by (test/task) |
|---|---|---|---|---|---|---|
| T-001 | Live voice call PCM buffers in RAM | **Information Disclosure** — Accidental disk recording, telemetry upload, or logging of private voice conversations | Low | High | `DR-006` volatile-only ring buffers (`< 150 ms` retention), `NFR-007` zero-network crate ban in `deny.toml` + `clippy.toml` | `crates/noisex-core/tests/privacy_fs_guard.rs` & CI `cargo deny` |
| T-002 | Bidirectional Virtual Audio Cable & `Mic Monitor` routing | **Denial of Service / Safety** — Positive-feedback acoustic howl deafening user on headphones or disrupting call | High | High | `DR-001`, `DR-002` `Feedback Loop Guard` pre-start check + `DR-004` `60 s` / window-hide `Mic Monitor` auto-shutoff + `DR-007` `Soft Limiter` (`≤ -0.1 dBFS`) | `crates/noisex-core/tests/routing_validator.rs` & `crates/noisex-core/tests/e2e_flow001_outbound_onboarding_and_monitor.rs` |
| T-003 | `%APPDATA%\noiseX\config.toml` & CLI `.wav` inputs | **Tampering / Denial of Service** — Crafted `NaN`/`Inf` floats, huge files, or malformed headers causing panics, IIR filter blowup, or OOM | Medium | Medium | `64 KB` config size cap, `DR-007` finite-float clamping & denormal flush, streaming `4096`-frame WAV reader, atomic backup recovery | `crates/noisex-core/tests/config_persistence.rs` & `crates/noisex-dsp/tests/nan_and_denormal_guard.rs` |
| T-004 | Embedded `DeepFilterNet3` ONNX model weights | **Tampering** — Corrupted or swapped external `.onnx` files executing malformed tensor graphs | Low | High | Embed verified `DeepFilterNet3` ONNX bytes directly into the Rust binary via `include_bytes!` (with SHA-256 build-time verification) rather than loading untrusted loose `.onnx` files from disk | Build script / compile-time SHA-256 check in `noisex-dsp` |
| T-005 | Third-party Windows ASIO COM drivers (e.g., buggy vendor `.dll` loaded in-process) | **Denial of Service / Memory Safety** — Unsafe C++ COM driver calls via `cpal/asio` | Low | Medium | Encapsulate `unsafe` Win32/ASIO FFI strictly inside `noisex-audio` (`#![forbid(unsafe_code)]` enforced on `noisex-dsp`, `noisex-core`, `noisex-app`, `noisex-cli`); `DR-003` blocks multi-ASIO driver conflicts | Workspace `forbid(unsafe_code)` lint check |
| T-006 | Third-party Cargo crate dependencies | **Tampering / Supply Chain** — Compromised or copyleft/unmaintained crate pulled into build | Low | High | Commit `Cargo.lock`, enforce `cargo deny check advisories bans licenses sources` in CI (`NFR-011`) | CI `cargo deny` gate |

---

## Secrets and keys

- **Runtime secrets:** **None.** `noiseX` requires zero API keys, database passwords, or encryption secrets.
- **Release code signing (R2+ optional):** If Windows Authenticode signing is added in R2, signing certificates live exclusively in GitHub Actions / Windows Certificate Store secrets—never in the repository.

## Privacy and compliance

| Item | Decision |
|---|---|
| Personal data collected and purpose | Zero personal data collected. Live voice audio is processed strictly in volatile in-process memory to remove background noise for the local user's active call. |
| Lawful basis / consent | Local user-initiated desktop audio utility (explicit Start/Stop control + system tray indicator). |
| Retention and deletion | Live PCM buffers overwritten continuously within `< 150 ms`; `config.toml` and local logs deleted cleanly by deleting `%APPDATA%\noiseX` and `%LOCALAPPDATA%\noiseX`. |
| Applicable regulations | Call-recording privacy laws avoided by design (`DR-006`); open-source BSD-3/MIT/Apache-2.0 attribution (`THIRD_PARTY_NOTICES.md`); Steinberg ASIO SDK non-redistribution (`A-005`). |
| Data residency | 100% local user machine (Windows 10/11). |

## AI safety (neural audio models)

`noiseX` does **not** use generative LLMs or autonomous tool-using agents at runtime. It runs deterministic, fixed-topology signal-processing neural networks (`RNNoise` via `nnnoiseless` and `DeepFilterNet3` via `tract-onnx`) that predict spectral gains/filters (`[0.0, 1.0]` ERB masks and deep-filtering coefficients) over 48 kHz audio frames:
- **Output bounding:** Neural outputs only modulate spectral attenuation masks and are followed by `DR-007` finite-sample checks and the `Soft Limiter` (`[-1.0, 1.0]`), making arbitrary audio injection or unbounded gain explosion impossible.
- **Immutable weights:** Both `Eco` and `Max` weights are compiled directly into the binary (`T-004`), with zero runtime model downloads.

## Security verification

- `#![forbid(unsafe_code)]` enforced at crate root of `noisex-dsp`, `noisex-core`, `noisex-app`, and `noisex-cli` (only `noisex-audio::mmcss` may call `windows-rs` Win32 MMCSS FFI in an audited `< 50`-line module).
- `cargo clippy --workspace --all-targets -- -D warnings` with disallowed `std::net` types.
- `cargo deny check advisories licenses bans sources` on every CI run.
- Property/fuzz tests feeding `NaN`, `Inf`, denormals, and extreme amplitudes (`±1e30`) into `DspChain` (`DR-007`).
