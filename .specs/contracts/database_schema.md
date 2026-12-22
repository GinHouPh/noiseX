---
tier: 3
role: database-schema
depends-on: architecture/data_model.md · architecture/system_design.md
feeds-into: implementation/backend_guide.md · implementation/testing_strategy.md
owner: AI-generated — never edited directly
sync-rule: Regenerate entirely when data_model.md changes. Never patch manually.
db-dialect: Local Atomic TOML Document (%APPDATA%\noiseX\config.toml — no relational SQL engine per ADR-005)
updated: 2026-12-18
---

# Database & Persistence Schema (`config.toml`)

> AI instruction: Per `ADR-005`, `noiseX` uses zero SQL servers or embedded SQLite libraries. Durable state consists exclusively of the single-document TOML file `%APPDATA%\noiseX\config.toml` derived 1-to-1 from `AppConfig` in `architecture/data_model.md`. Do not invent TOML keys that do not exist in `data_model.md`.

---

## Migration & durability strategy

- **Storage path:** `%APPDATA%\noiseX\config.toml` (resolved via `dirs::config_dir()` / `APPDATA` environment variable on Windows, falling back to `./config.toml` in portable/sandbox test overrides).
- **Atomic write protocol (`NFR-009`):**
  1. Serialize `AppConfig` to UTF-8 TOML string in memory.
  2. Write complete bytes + `sync_all()` to `%APPDATA%\noiseX\config.toml.tmp`.
  3. Atomically replace target via `std::fs::rename("config.toml.tmp", "config.toml")`.
- **Schema versioning & forward migration:**
  - Root integer key `schema_version = 1`.
  - On load, `ConfigStore` caps file read at `64 KB` (`T-003`), parses into `toml::Value`, inspects `schema_version`, applies sequential pure migration functions (`v1 → v2`, etc.) if needed, deserializes into `AppConfig` with `#[serde(default)]`, and runs `AppConfig::sanitize_in_place()` (`DR-007` clamping).
- **Corruption recovery (`WF-004`, `US-009`):**
  - If UTF-8 decoding or `toml::from_str` fails, copy the unreadable file to `%APPDATA%\noiseX\config.toml.bak`, emit `EngineErrorCode::ErrConfigCorrupt`, and boot cleanly with `AppConfig::default()`.

---

## Physical TOML Schema (`schema_version = 1`)

Derived strictly from `architecture/data_model.md` → `AppConfig`, `PipelineEndpointConfig`, `EndpointRef`, and `DspConfig`:

```toml
# %APPDATA%\noiseX\config.toml
schema_version = 1
pipeline_mode = "outbound_only"         # "outbound_only" | "inbound_only" | "bidirectional"
auto_start_pipelines = false
start_minimized_to_tray = false
launch_at_login = false                 # HKCU\...\Run auto-launch (--minimized) per DR-011
hotkey_bypass = "Ctrl+Alt+B"            # rebindable global hotkey (US-011)
hotkey_tx_mute = "Ctrl+Alt+M"           # rebindable global hotkey (US-011, DR-010)
rx_channel_mode = "mono_centered"       # "mono_centered" | "dual_stereo"
ui_advanced_open = false

[outbound_tx]
preferred_buffer_frames = 192           # optional u32 (4.0 ms @ 48 kHz), clamped to [64, 2048]

[outbound_tx.input_device]              # optional table (omitted when unset)
host = "wasapi"                         # "wasapi" | "asio"
device_id = "{0.0.1.00000000}.{guid-mic}"
display_name = "Microphone (USB Condenser Mic)"
# asio_channel_index = 0                # optional u16 (only when host = "asio")

[outbound_tx.output_device]             # optional table (omitted when unset)
host = "wasapi"
device_id = "{0.0.0.00000000}.{guid-cable-a}"
display_name = "CABLE Input (VB-Audio Virtual Cable)"

[inbound_rx]
preferred_buffer_frames = 192

# [inbound_rx.input_device] and [inbound_rx.output_device] follow EndpointRef schema when configured

[mic_monitor_output]                    # optional table (omitted when unset)
host = "wasapi"
device_id = "{0.0.0.00000000}.{guid-headphones}"
display_name = "Headphones (Realtek Audio)"

[dsp]
profile = "eco"                         # "eco" | "max"
suppression_strength = 0.85             # f32 clamped to [0.0, 1.0] (DR-007)
hpf_enabled = true
hpf_cutoff_hz = 80.0                    # f32 clamped to [60.0, 120.0] (DR-007)
vad_gate_enabled = true
vad_gate_threshold_dbfs = -50.0         # f32 clamped to [-70.0, -20.0] (DR-007)
limiter_ceiling_dbfs = -0.5             # f32 clamped to [-6.0, -0.1] (DR-007)
```

---

## Constraint & Sanitization Rules (enforced on load and save)

| Key path | Constraint (`DR-007` & `security_model.md`) | Fallback on out-of-bounds / `NaN` |
|---|---|---|
| *(entire file)* | Byte length `≤ 65,536` bytes (`64 KB`) | Backup to `config.toml.bak` + factory defaults |
| `schema_version` | `== 1` (or `> 1` handled cleanly with unknown-version warning + `#[serde(default)]` partial load) | `1` |
| `*.device_id` | Non-empty UTF-8, `len ≤ 512` bytes | Truncate/clear to `None` + log `WARN` |
| `*.display_name` | UTF-8, `len ≤ 256` bytes | Truncate to `256` chars |
| `*.preferred_buffer_frames` | `Some(n)` clamped to `[64, 2048]` | Clamp to nearest bound |
| `dsp.suppression_strength` | Finite `f32` ∈ `[0.0, 1.0]` | Clamp `[0.0, 1.0]`; if `NaN` → `0.85` |
| `dsp.hpf_cutoff_hz` | Finite `f32` ∈ `[60.0, 120.0]` | Clamp `[60.0, 120.0]`; if `NaN` → `80.0` |
| `dsp.vad_gate_threshold_dbfs` | Finite `f32` ∈ `[-70.0, -20.0]` | Clamp `[-70.0, -20.0]`; if `NaN` → `-50.0` |
| `dsp.limiter_ceiling_dbfs` | Finite `f32` ∈ `[-6.0, -0.1]` | Clamp `[-6.0, -0.1]`; if `NaN` → `-0.5` |
| `hotkey_bypass`, `hotkey_tx_mute` | Non-empty, parseable accelerator string, `len ≤ 64` bytes | Fallback to defaults (`"Ctrl+Alt+B"` / `"Ctrl+Alt+M"`); if both resolve to the same chord, TX-mute binding is cleared to `""` (unbound) |

---

## Seed data (first-run bootstrap)

When `%APPDATA%\noiseX\config.toml` does not exist on first launch (`WF-004`):
1. Construct `AppConfig::default()` (`pipeline_mode = OutboundOnly`, `profile = Eco`, `suppression_strength = 0.85`, `rx_channel_mode = MonoCentered`, `hpf_enabled = true`, `vad_gate_enabled = true`, `auto_start_pipelines = false`).
2. Query `AudioBackend::list_endpoints(Wasapi)`:
   - Set `outbound_tx.input_device` to the Windows default physical capture endpoint (`is_default_os_device && !is_virtual_cable`).
   - Set `outbound_tx.output_device` to the first detected render `Virtual Audio Cable` (`direction == Output && is_virtual_cable`), or `None` if no virtual cable is installed yet.
   - Set `inbound_rx.output_device` and `mic_monitor_output` to the Windows default physical render endpoint (`direction == Output && is_default_os_device && !is_virtual_cable`).
3. Persist the seeded `AppConfig` atomically to `%APPDATA%\noiseX\config.toml`.

---

## Lookup & indexing rationale

Because `AppConfig` is a single `< 4 KB` in-memory Rust struct and `AudioEndpointInfo` lists contain `< 64` endpoints on a desktop PC, linear slice scans (`O(N)` where `N < 64`, `< 1 µs`) outperform hash/B-tree index structures with zero extra allocations.
