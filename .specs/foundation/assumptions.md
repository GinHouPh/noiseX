---
tier: 0
role: assumptions-register
depends-on: foundation/brief.md
feeds-into: foundation/risks.md · execution/spikes.md · domain/capabilities.md
owner: AI appends · human reviews
format: append-only — close or supersede entries, never delete them
updated: 2026-12-18
---

# Assumptions register

> AI instruction: An unanswered question never blocks the pipeline. Record it here as an assumption, act on it, and schedule a re-check. Build-mode agents also add entries (via PR) when a spec is ambiguous but not blocking. Review low-confidence entries at each gate; any assumption that would break the plan if wrong needs a spike or a human answer before G3.

---

## Open assumptions

## A-004: WASAPI Shared Mode with small period sizing (`cpal` buffer config / Windows 10+ low-latency audio engine) achieves ≤ 25 ms (`Eco`) and ≤ 35 ms (`Max`) end-to-end latency with VB-Cable
Status: open
Raised: 2026-12-18 · orchestrator · P1
Confidence: medium
Impact if wrong: Medium — if `cpal` default shared WASAPI uses 10 ms periods on both sides (`20 ms` I/O + `20 ms` `Max` DSP = `40 ms`), we will invoke `IAudioClient3::InitializeSharedAudioStream` via `windows-rs` or tune drift ring-buffer targets to stay ≤ 35 ms.
Re-check: P5/M1 Spike `SPK-002` (before `TASK-011`)
Source: Windows WASAPI architecture constraints (`foundation/research.md`)

---

## Closed assumptions

## A-003: DeepFilterNet3 (`Max` profile) can execute in 100% Pure Rust via `tract-onnx 0.23` + `realfft 3.5` at RTF ≤ 0.20 per 48 kHz mono stream on modern desktop CPUs
Status: broken (superseded by `ADR-008` / `CR-002`)
Raised: 2026-12-18 · orchestrator · P1
Confidence: medium
Impact if wrong: High — addressed via `SPK-001` and `ADR-008`.
Re-check: M1 Runtime Spike Gate `SPK-001`
Source: Crates.io & upstream `Rikorose/DeepFilterNet` discovery scan
Resolution: Disproved in `SPK-001` on 2026-12-22 (`tract-onnx 0.23.11` allocated ~321 heap tensors/frame and `DFNet3_ll` measured `39 MB` / `RTF 0.6077`). Resolved via Human-approved `ADR-008` (`CR-002`) adopting the 100% zero-allocation Pure-Rust Hybrid `MaxDenoiserStage` (`nnnoiseless` GRU + `realfft` 960-pt STFT + 32-band ERB + 10 ms lookahead transient suppressor + 5-tap complex deep filter).

## A-005: ASIO backend is gated behind a Cargo feature flag (`--features asio`) so standard development/CI builds succeed without the proprietary Steinberg ASIO SDK installed
Status: confirmed
Raised: 2026-12-18 · orchestrator · P0
Confidence: high
Impact if wrong: Low.
Re-check: Gate G2 and `SPK-003`
Source: `cpal` / `asio-sys` build requirements and Steinberg SDK redistribution terms
Resolution: Confirmed by Project Owner at Gate G2 approval (`ADR-006`) and `cpal` upstream feature audit (`SPK-003`) on 2026-12-18.

## A-001: Users supply third-party Virtual Audio Cable drivers (e.g., VB-Cable, VB-Cable A+B, VAC) rather than noiseX shipping a kernel `.sys` driver
Status: confirmed
Raised: 2026-12-18 · orchestrator · P0
Confidence: high
Impact if wrong: Building and EV-code-signing a Windows kernel WaveRT audio driver costs $$$/year and weeks of WDK work.
Re-check: Gate G1
Source: Human goal statement ("It must use sound drivers such as VC cable or ASIO4ALL")
Resolution: Confirmed by Project Owner at Gate G1 approval on 2026-12-18.

## A-002: Global keyboard hotkeys and Windows startup registry auto-launch are deferred to R2 (v1.1), while MVP includes Mic Monitor ("Hear Myself") and Live Diagnostics
Status: confirmed
Raised: 2026-12-18 · orchestrator · P0
Confidence: high
Impact if wrong: Low — 1–2 small R2 tasks.
Re-check: Gate G1
Source: Brainstorm blueprint recommendation
Resolution: Confirmed by Project Owner at Gate G1 approval on 2026-12-18.

## A-006: Target platform is 64-bit Windows 10 (21H2+) and Windows 11 (`x86_64-pc-windows-msvc`) with zero paid cloud or licensing budget ($0 external spend)
Status: confirmed
Raised: 2026-12-18 · orchestrator · P0
Confidence: high
Impact if wrong: Low.
Re-check: Gate G1
Source: Environment scan (`win32`) and brainstorm confirmation
Resolution: Confirmed by Project Owner at Gate G1 approval on 2026-12-18.

## A-007: noiseX is shipped as a free/local standalone desktop utility with no licensing server, paywall, or SaaS billing integration
Status: confirmed
Raised: 2026-12-18 · orchestrator · P0
Confidence: high
Impact if wrong: Medium.
Re-check: Gate G1
Source: `foundation/brief.md` §Business context
Resolution: Confirmed by Project Owner at Gate G1 approval on 2026-12-18.
