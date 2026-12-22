# noiseX

A real-time, pure-Rust voice-call noise cancellation engine for Windows. noiseX routes
your physical microphone and headphones through virtual audio cables (VB-Cable),
removes keyboard/fan/room noise with a hybrid classical + neural DSP chain, and feeds
clean audio to Zoom, Teams, Discord, and similar call apps — controlled from a compact
window that minimizes to the Windows system tray.

- **Directions:** Outbound (your mic), Inbound (callers' audio), or Bidirectional (both)
- **Profiles:** `Eco` (RNNoise-core, very low CPU) and `Max` (zero-allocation hybrid
  deep-filter, stronger suppression) — switchable live, with a suppression-strength slider
- **Feedback Loop Guard:** invalid routings (single-cable bidirectional, monitor
  loopback, multiple ASIO drivers) are blocked before audio ever starts
- **"Test Mic":** one-click self-audition with 60-second auto-shutoff
- **Keyboard shortcuts (R2):** rebindable global hotkeys for Bypass and TX Mute, plus opt-in "Start with Windows" minimized-to-tray login launch
- **Privacy by design:** no network sockets, and live-call audio is never written to disk

## Requirements

- Windows 10/11 (x64)
- [VB-Cable](https://vb-audio.com/Cable/) installed (one cable for Outbound-only or
  Inbound-only; **two** cables — e.g. VB-Cable A + VB-Cable B — for Bidirectional)
- To build from source: Rust `1.87+` (`x86_64-pc-windows-msvc`)

## Build & run

```powershell
cargo fetch --locked
cargo build --workspace
cargo run --release -p noisex-app     # desktop GUI + system tray
cargo run --release -p noisex-cli -- devices   # list audio endpoints
```

Optional ASIO support (requires the Steinberg ASIO SDK in `CPAL_ASIO_DIR`):

```powershell
cargo build --workspace --release --features noisex-audio/asio
```

Configuration is stored atomically at `%APPDATA%\noiseX\config.toml` and survives restarts.

## Quickstart — Outbound (clean up your microphone)

Use one virtual cable. This is the setup for Zoom / Teams / Discord:

1. Install VB-Cable (creates `CABLE Input` / `CABLE Output` endpoints).
2. Launch `noiseX.exe`. On first run it auto-selects your default microphone as the
   TX input and `CABLE Input [Virtual Cable]` as the TX output.
3. Click **Test Mic** to hear your denoised voice in your headphones (auto-stops after
   60 s, or immediately when you close the window). Pick `Eco` or `Max`, drag
   **Suppression Strength**, and use **Bypass** to A/B against the unprocessed mic.
4. Click **Start Engine**.
5. In your call app, set the microphone to **`CABLE Output`** (the VB-Cable capture
   endpoint). Your voice now arrives denoised.

## Quickstart — Inbound (clean up callers' audio)

Use one virtual cable:

1. Launch `noiseX.exe` and select **Inbound** in the Routing card.
2. Set **RX Input** to `CABLE Output [Virtual Cable]` and **RX Output** to your
   headphones/speakers. Choose `MonoCentered` (callers centered) or `DualStereo`
   (preserve left/right panning) in the Advanced drawer.
3. Click **Start Engine**.
4. In your call app, set the speaker output to **`CABLE Input`**. Callers' audio now
   flows through noiseX (and its noise gate / limiter) before reaching your ears.

## Quickstart — Bidirectional (both directions at once)

Use **two** virtual cables (a single cable can never be used in both directions — the
Feedback Loop Guard will block it):

1. Install VB-Cable A and VB-Cable B (or VB-Cable + a second virtual cable).
2. Select **Bidirectional (Both)**.
3. **TX:** physical mic → `CABLE-A Input`; in the call app choose `CABLE-A Output` as mic.
4. **RX:** `CABLE-B Output` → your headphones; in the call app choose `CABLE-B Input` as speaker.
5. Click **Start Engine**. Both directions denoise independently, with clock-drift
   compensation when the endpoints run on different clocks.

## System tray

Closing the window (`X`) hides noiseX to the system tray — processing continues at
0% GPU. Right-click the tray icon for **Open noiseX**, **Bypass Noise Cancellation**,
**Mute TX**, **Start / Stop Engine**, and **Quit noiseX**. Only one instance runs at a time;
launching noiseX again simply restores the existing window. Unplugging a USB device
mid-call degrades only the affected direction; replugging auto-recovers within seconds.

## Keyboard Shortcuts

Global hotkeys work while any call app has focus (rebindable in the Advanced drawer;
empty = unbound; conflicts show a non-blocking banner and keep the previous binding):

| Shortcut (default) | Action |
|---|---|
| `Ctrl+Alt+B` | Toggle Bypass Mode (dry/unprocessed A/B) |
| `Ctrl+Alt+M` | Toggle TX Mute (callers hear silence; RX unaffected) |

TX Mute keeps the pipeline running and overrides Bypass — callers hear nothing from
your microphone until you unmute, while you still hear them normally.

## Start with Windows

Enable **Start with Windows (minimized to tray)** in the Advanced drawer to launch
noiseX automatically at sign-in, hidden in the tray (per-user `HKCU\...\Run` entry
with `--minimized`; disabling the checkbox removes it). If **auto-start pipelines**
is on in `config.toml`, your last pipeline mode also starts automatically; otherwise
noiseX waits in the tray until you press Start.

## CLI (`noisex-cli`)

```powershell
cargo run --release -p noisex-cli -- devices                 # endpoint table (`--json` supported)
cargo run --release -p noisex-cli -- process -i noisy.wav -o clean.wav --profile max --strength 1.0
cargo run --release -p noisex-cli -- bench --profile both --assert-budgets
```

## Verification

Canonical commands (see `.specs/implementation/infrastructure.md`):

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check advisories bans licenses sources
pwsh -NoProfile -File scripts/demos/demo_s003.ps1   # full MVP scorecard demo
```

## Troubleshooting

- **"Bidirectional needs two virtual cables"** — you routed both directions through the
  same cable; install a second virtual cable (see Bidirectional above).
- **No `[Virtual Cable]` badges in device lists** — VB-Cable is not installed; click
  **Refresh Devices** after installing it. "Test Mic" still works without any cable.
- **Mic Monitor will not start** — the monitor output must be physical headphones/speakers
  (never a virtual cable, which would feed your voice back into the call), and the
  noiseX window must be open.
- **Rollback** — quit noiseX from the tray and switch your call app back to the physical
  microphone. No other system changes are made.
