---
tier: 0
role: risk-register
depends-on: foundation/brief.md · foundation/assumptions.md · foundation/research.md
feeds-into: execution/spikes.md · execution/milestones.md · operations/release_plan.md
owner: AI appends · human reviews
format: append-only — close items, never delete them
updated: 2026-12-18
---

# Risk register

> AI instruction: Seed this in P1, extend it in P4 and P5, review it at every gate and milestone. Every risk rated High must have a mitigation that is a task, a spike, or an accepted decision. Do not confuse risks (things that might happen) with `state/known_issues.md` (things that already are).

---

## Scoring

| | Impact: Low | Impact: Medium | Impact: High |
|---|:-:|:-:|:-:|
| **Likelihood: High** | Medium | High | High |
| **Likelihood: Medium** | Low | Medium | High |
| **Likelihood: Low** | Low | Low | Medium |

---

## Open risks

## R-001: Clock drift between physical Audio Endpoint and Virtual Audio Cable causes periodic crackling (XRuns) or growing call delay
Status: open
Category: technical
Likelihood: high      Impact: high      Rating: high
Description: A physical USB/onboard microphone crystal and a software Virtual Audio Cable (or physical headphone DAC) run on unsynchronized clocks (typically ±20 to ±150 ppm). Over a 30–60 minute voice call, a fixed-ratio pipeline will inevitably empty or overflow its ring buffer.
Trigger / early warning: Ring-buffer fill level drifts monotonically away from target midpoint during a 10-minute test stream, or `xrun_count > 0`.
Mitigation: `SPK-002` (WASAPI + PI adaptive drift controller over `rubato::FastFixedIn` / asynchronous resampler) + dedicated soak test in Milestone 1 (`OBJ-002`).
Owner: architect      Raised: 2026-12-18      Review: G2

## R-002: Acoustic / virtual-cable feedback loop in Bidirectional mode deafens user or disrupts live call
Status: open
Category: product
Likelihood: high      Impact: high      Rating: high
Description: Standard free VB-Cable provides only one virtual cable. If a user enables `Bidirectional` mode using the same Virtual Audio Cable for both Outbound Pipeline (TX) output and Inbound Pipeline (RX) input—or routes Mic Monitor back into an active input—an immediate positive-feedback howl occurs.
Trigger / early warning: User selects `Bidirectional` when only 1 Virtual Audio Cable is present on the system, or selects overlapping endpoint IDs/cable pairs.
Mitigation: Mandatory `Feedback Loop Guard` domain rules (`DR-001`, `DR-002`) enforced before stream start, paired with clear UI remediation message and auto-disabling `Mic Monitor` timeout (`DR-004`).
Owner: architect      Raised: 2026-12-18      Review: G1

## R-003: Stale `deep_filter 0.2.5` crate on crates.io blocks clean Cargo compilation or misses `Max` profile CPU budget
Status: open
Category: dependency
Likelihood: medium      Impact: high      Rating: high
Description: `deep_filter` on crates.io was last published in July 2022 and pins old `tract`/`ndarray` versions, whereas `tract-onnx` is at `0.23.11` (Nov 2026). Naive dependency inclusion could cause version bloat, compilation errors on Rust 2024/1.85+, or excessive CPU usage when running 3 channels (TX mono + RX DualStereo).
Trigger / early warning: `SPK-001` fails to compile cleanly or shows single-channel RTF > 0.20 in release builds.
Mitigation: `SPK-001` evaluates building a lean internal `dfnet3` module directly on `tract-onnx 0.23.11` + `realfft 3.5.1` using official MIT/Apache-2.0 DFNet3 ONNX models, plus pre-allocating all tensor scratch buffers at pipeline startup.
Owner: architect      Raised: 2026-12-18      Review: G2

## R-004: ASIO4ALL single-driver exclusivity prevents opening an ASIO input and a WASAPI Virtual Audio Cable simultaneously under one host
Status: open
Category: technical
Likelihood: medium      Impact: medium      Rating: medium
Description: ASIO drivers on Windows typically expose a single hardware interface per process, while VB-Cable is a WDM/WASAPI endpoint (unless wrapped inside ASIO4ALL, which exclusively locks WDM endpoints from Zoom/Discord).
Trigger / early warning: User selects ASIO for an XLR interface input while needing to output to VB-Cable for Discord/Teams.
Mitigation: Support **per-endpoint Audio Host Backend** (e.g., ASIO Input from XLR interface → `noiseX` DSP → WASAPI Shared Output to VB-Cable!) and validate in `SPK-003`.
Owner: architect      Raised: 2026-12-18      Review: G2

## R-005: USB mic or Bluetooth headset disconnects mid-call, crashing or wedging audio threads
Status: open
Category: operational
Likelihood: medium      Impact: medium      Rating: medium
Description: Windows invalidates `IAudioClient` handles immediately when a USB device unplugs or Bluetooth profile switches (`AUDCLNT_E_DEVICE_INVALIDATED`). Unhandled stream errors can panic or freeze the GUI if coupled via blocking locks.
Trigger / early warning: `cpal` stream error callback fires on unplug.
Mitigation: Non-blocking lock-free error event channel transitions the affected `AudioPipeline` to `degraded_device_lost`, updates tray icon state, and polls every 2 seconds to auto-reconnect when the endpoint returns.
Owner: architect      Raised: 2026-12-18      Review: G2

## R-006: Background CPU load (games, compiler builds, screen share) starves DSP worker threads, causing audio dropouts
Status: open
Category: technical
Likelihood: medium      Impact: high      Rating: high
Description: Standard Windows normal-priority worker threads can be preempted for 15–30 ms under 100% CPU load, exceeding our 10–20 ms DSP frame budget.
Trigger / early warning: `xrun_count` increments during concurrent `cargo build` stress test.
Mitigation: Register all DSP worker threads with Windows MMCSS `"Pro Audio"` (`AvSetMmThreadCharacteristicsW`) and enforce zero heap allocations / zero mutexes on audio and DSP hot paths.
Owner: architect      Raised: 2026-12-18      Review: G2

## R-007: Default WASAPI Shared Mode 10 ms period sizing pushes `Max` profile end-to-end latency above 35 ms (`OBJ-001`)
Status: open
Category: technical
Likelihood: medium      Impact: medium      Rating: medium
Description: Windows WASAPI Shared Mode defaults to 10 ms periods on capture and render (`10 ms` input + `20 ms` `Max` DSP frame + `10 ms` output = `40 ms` before optimization), risking breach of `OBJ-001` (`≤ 35 ms` in `Max` profile).
Trigger / early warning: `SPK-002` measures total pipeline latency `> 35 ms` in `Max` profile under default `cpal` shared stream config.
Mitigation: Request low-latency shared periods (`IAudioClient3` / `cpal::BufferSize::Fixed` 128–240 frames = `2.6–5 ms` where driver permits) and tune SPSC drift-buffer target midpoint in `SPK-002`.
Owner: architect      Raised: 2026-12-18      Review: G2

---

## Closed risks

<!-- Keep for the audit trail. -->
