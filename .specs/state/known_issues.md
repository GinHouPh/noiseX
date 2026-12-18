---
role: known-issues-and-tech-debt
format: close items, never delete them — history matters
read: before touching any area flagged below
owner: AI appends · human reviews
updated: 2026-12-18
---

# Known issues

> AI instruction: Before generating code in an area listed here, read the relevant entry. Do not "fix" items marked as intentionally deferred — they are deferred for a reason. When resolving an issue, mark it closed with the date and resolution. Never delete entries.

---

## Open issues

*(No open runtime defects yet — repository is in Plan mode.)*

---

## Tech debt

### ISSUE-001: External Virtual Audio Cable prerequisite instead of bundled signed kernel driver
Status: open
Severity: tech-debt
Area: `crates/noisex-audio` · onboarding UX
Reported: 2026-12-18
Description: By design (`ADR-001`, `A-001`), `noiseX` v1.0 pairs with third-party Windows Virtual Audio Cables (VB-Cable, VB-Cable A+B, VAC) rather than developing and Microsoft-attestation-signing a custom WDM/WaveRT `.sys` kernel driver. Users must install VB-Cable separately (and a second virtual cable for `Bidirectional` mode).
Workaround: Automatic Virtual Audio Cable badge detection (`US-005`), `Feedback Loop Guard` (`DR-001`), and first-run setup guidance banner (`WF-004`).
Resolution: Deferred intentionally beyond v1.0; revisit only if commercial distribution justifies EV kernel driver signing.
Linked task: —

### ISSUE-002: Proprietary Steinberg ASIO SDK excluded from repo and gated behind `--features asio`
Status: open
Severity: tech-debt
Area: `crates/noisex-audio` · CI build matrix
Reported: 2026-12-18
Description: Steinberg's ASIO SDK license prohibits redistributing raw SDK headers inside a public open-source repository (`A-005`). Default `cargo build` and standard CI jobs compile `Wasapi` only; full ASIO support requires building with `--features asio` and `CPAL_ASIO_DIR` pointing to a local Steinberg ASIO SDK checkout.
Workaround: `AudioBackend` trait abstracts WASAPI and ASIO cleanly, and CI runs both default (`Wasapi`) checks and a mock/stubbed backend contract test; release packaging documents `CPAL_ASIO_DIR`.
Resolution: Accepted licensing boundary (`ADR-004`).
Linked task: —

### ISSUE-003: Pre-allocating both `Eco` and `Max` DenoiserStages per active channel uses ~12–18 MB extra RAM
Status: open
Severity: tech-debt
Area: `crates/noisex-dsp`
Reported: 2026-12-18
Description: Holding pre-initialized `Eco` (`nnnoiseless`) and `Max` (`DeepFilterNet3` `tract-onnx` plan) states simultaneously per active pipeline channel enables click-free `< 20 ms` hot-swapping (`US-001`, `DR-005`), trading ~15 MB RAM while well inside the `< 80 MB` `NFR-005` budget.
Workaround: None needed within `< 80 MB` target; lazy off-thread background swap can be introduced if channel counts ever exceed 4.
Resolution: Accepted trade-off for hard real-time safety.
Linked task: —

---

## Closed issues

*(None yet.)*
