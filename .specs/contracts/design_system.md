---
tier: 3
role: design-system-and-tokens
depends-on: foundation/brief.md · domain/nfr.md · domain/capabilities.md
feeds-into: contracts/ui_contracts.md · implementation/frontend_guide.md
owner: AI-generated in P4 · human-approved
sync-rule: If a token or rule changes, regenerate ui_contracts.md component styles and the frontend theme file.
updated: 2026-12-18
---

# Design system (`eframe` / `egui` Studio Dark Theme)

> AI instruction: `noisex-app` applies centralized Rust `DesignTokens` (`crates/noisex-app/src/theme.rs`) onto `egui::Style` and `egui::Visuals`. Never hardcode ad-hoc `Color32::from_rgb(...)` or magic pixel paddings inside widget draw methods.

---

## Brand and tone

**Voice:** Calm, technical, trustworthy studio hardware utility.
**Three adjectives:** **Crisp · Zero-clutter · Instant**.
**Never sounds like:** Hype-filled "AI magic" marketing, gamified neon bloatware, or cryptic COM hex-code errors.

## Design tokens

All foreground-on-surface pairs satisfy WCAG 2.2 AA (`≥ 4.5:1` text contrast, `≥ 3.0:1` non-text UI indicators per `NFR-010`):

| Group | Token (`DesignTokens`) | Value (Hex / px) | Contrast vs `surface` | Use |
|---|---|---|---|---|
| Color | `color.bg_canvas` | `#111418` | — | Window root canvas background |
| Color | `color.surface_card` | `#1A1F26` | — | Section cards (`PipelineRoutingCard`, `DspControlsCard`) |
| Color | `color.surface_elevated` | `#242B35` | — | Dropdown popups, slider tracks, Advanced Drawer |
| Color | `color.border_subtle` | `#323B48` | — | Card borders & dividers (`1 px`) |
| Color | `color.text_primary` | `#F1F5F9` | `14.8 : 1` | Primary labels, active device names, headings |
| Color | `color.text_muted` | `#9CA8B8` | `6.4 : 1` | Helper captions, diagnostics footer, dB scale ticks |
| Color | `color.accent_primary` | `#38BDF8` (Sky 400) | `7.9 : 1` | Active mode pills, focus rings (`2 px`), Suppression Strength fill |
| Color | `color.status_active` | `#34D399` (Emerald 400) | `8.5 : 1` | `Running` pipeline badge, clean output meter (`< -6 dBFS`), attenuation bar |
| Color | `color.status_warning` | `#FBBF24` (Amber 400) | `9.8 : 1` | `Bypassed`, `DegradedDeviceLost`, `Mic Monitor` countdown, `-6..-1 dBFS` meter zone |
| Color | `color.status_danger` | `#F87171` (Red 400) | `5.6 : 1` | `Error` banner, `Feedback Loop Guard` violation border, `> -1 dBFS` peak warning |
| Type | `font.sans` | Built-in `egui` Proportional (`Inter` / clean sans fallback) | — | Labels, dropdowns, buttons (`13.5 px` body, `15.5 px` section header, `11.5 px` caption) |
| Type | `font.mono` | Built-in `egui` Monospace | — | Live dBFS meters, `latency_ms`, `RTF`, `XRun` counters (prevents layout jitter as digits change!) |
| Space | `space.xs / sm / md / lg` | `4.0 / 8.0 / 12.0 / 16.0` logical px | — | 4-pt spacing grid across all cards and controls |
| Radius | `radius.sm / md / pill` | `4.0 / 8.0 / 999.0` px | — | Buttons/inputs (`4 px`), Cards (`8 px`), Status/Virtual-Cable badges (`pill`) |
| Motion | `meter.release_ms` | `200 ms` exponential decay (`60 Hz`) | — | Smooth readable audio level meter falloff (`0` repaints when hidden) |

### Studio Dark Evolved amendments (`CR-006`, approved 2026-12-22)

Additive only — every token above is retained unchanged; all existing contrast pairs still gate the build (`theme_accessibility.rs`):

| Group | Token | Value | Use |
|---|---|---|---|
| Color | `color.bg_gradient_start` → `color.bg_canvas` | `#242B35` → `#111418` (diagonal) | Decorative canvas only — text/UI never sits directly on the gradient |
| Color | `color.dial_arc` | `#38BDF8` → `#34D399` (sky → emerald) | `SuppressionDial` filled arc on its dark track; decorative (value is always also shown as `%` text) |
| Radius | `radius.lg` | `16.0` px | Evolved cards and dial surround (was `radius.md` `8.0` for flat cards) |
| Border | selected card | `2 px` `accent_primary` border **plus** `ON`/selected text label | Selection is never conveyed by color alone (`NFR-010`) |

Explicitly excluded (reference-image elements rejected in `CR-006` Option B): photographic hero, vertical title text, rainbow/temperature dial, phone-shell framing. Semantic status colors are unchanged: emerald = `Running`, amber = `Bypassed`/warning, red = error.

### Skeuomorphic control-surface amendments (`CR-008`, approved 2026-12-23)

Supersede the `CR-006` *visual* layer only (behaviour, dial mapping, and keyboard semantics retained). Source reference: `skeuomorphic_control_surface_reference_v2.html` (light audio-hardware panel). Token **names** are kept; values flip to the light palette so every existing panel follows without rewiring:

| Group | Token | `CR-006` value → `CR-008` value | Use |
|---|---|---|---|
| Color | `color.bg_canvas` | `#111418` → `#B5B5B5` | Panel surface (brushed light metal) |
| Color | `color.surface_card` / `color.surface_elevated` | `#1A1F26`/`#242B35` → `#C9C9C9`/`#DCDCDC` | Raised cards / popups on the light panel |
| Color | `color.text_primary` / `color.text_muted` | `#F1F5F9`/`#9CA8B8` → `#252525`/`#404040` | Ink on light metal (`≥ 4.5:1` vs canvas + card, test-gated) |
| Color | `color.accent_primary` | `#38BDF8` → `#0B5563` | Dark cyan for text/focus on light (`≥ 4.5:1`); bright `#35E4D2` retained only as `color.led_cyan` decoration on dark bezels |
| Color | `color.status_active` / `_warning` / `_danger` | emerald/amber/red brights → `#055C3F` / `#7C4A03` / `#9B111E` | Dark-on-light text/border variants (`≥ 4.5:1` text, `≥ 3.0:1` non-text vs canvas); bright forms only on dark pills/bezels |
| Material | `color.raised_*` / `color.recessed_*` | `#EEEEEE→#999999` / `#858585→#D0D0D0` | Raised (cards, keys) vs recessed (tracks, wells) bevel pairs — painted as layered offset rects + highlight/shadow edge lines in `egui` (no CSS) |
| Material | `color.power_red` | `#E20D2A` (desaturated grey-red when off) | Dial-centre power button; off state also changes its text label (Start/Stop) |

Interaction invariants from the reference, now contractual: bezels/tracks/labels are **fixed** — only rotors/knobs move; rotary drag clamps `-135°..+135°`; every switch shows its state as **text** (`ON`/`OFF`) at the knob position; the power button's pressed state is exposed to AccessKit (`toggle` semantics), never color alone.

## Components

| Component | Variants | States | Notes |
|---|---|---|---|
| `SegmentedSelector<T>` | 2-way (`Eco`/`Max`), 3-way (`PipelineMode`) | `selected`, `unselected`, `hover`, `focus`, `disabled` | Full keyboard `Tab` + `Left`/`Right`/`Space` support |
| `EndpointComboBox` | `Input`, `Output` | `default`, `open`, `focus`, `invalid_loop` (red border), `missing` | Appends `[Virtual Cable]` pill badge when `is_virtual_cable == true` |
| `LevelMeterBar` | `SignalDbfs` (`-96..0`), `AttenuationDb` (`0..30 dB`) | `active`, `bypassed` (dimmed), `stopped` (`-96 dBFS`) | Uses `font.mono` readout on right edge (`-18.4 dB`) |
| `StatusBadge` | `Running`, `Bypassed`, `DeviceLost`, `Stopped`, `Error` | — | Always combines icon glyph + text word + semantic color (`NFR-010`) |
| `StatusBanner` | `Info` (first-run), `Warning` (device lost / config recovered), `Error` (loop guard) | `visible`, `dismissed` | Wraps text cleanly; includes optional action button (`Retry` / `Dismiss`) |
| `SuppressionDial` (`CR-006`) | `0–100%` circular dial, centre Start/Stop button | `drag`, `keyboard` (`±1%` / `±5%`), `disabled` (invalid routing) | Replaces the horizontal slider in `DspControlsCard`; value always mirrored as `%` text + `set_suppression_strength` call identical to the slider |
| `ModeCard` (`CR-006`) | `Eco`, `Max`, `Bypass`, endpoint cards | `selected` (2 px border + text), `unselected`, `hover`, `focus`, `disabled` | Card rendering of existing selectors; selected state is text (`ON`/`BYPASSED`), never color alone |
| `SkeuoToggle` (`CR-008`) | pill switch, `ON`/`OFF` text in track | `on` (knob right, cyan text on dark track), `off` (knob left), `hover`, `focus`, `disabled` | Bypass (header) + `Test Mic` (meters); click/`Space` toggles; AccessKit `toggle` info |
| `SkeuoKey` (`CR-008`) | transport key | `default`, `selected` (cyan inner border + text), `hover`, `focus`, `disabled` | Header Start/Stop + Refresh; Eco/Max switch-bank cells reuse the key + LED dot |
| `PowerButton` (`CR-008`) | red centre button on the rotary | `running` (saturated red), `off` (desaturated + `Start` label), `disabled` | SuppressionDial centre; same Start/Stop gating as `HeaderStatusBar` |

## Responsive & Window sizing rules

| Mode | Logical dimensions | Layout rule |
|---|---|---|
| Compact Main View (Drawer closed) | `420 × 560` px (min `380 × 500`) | Single vertical column of 3 cards + header + diagnostics footer; zero horizontal scrollbars |
| Expanded View (Advanced Drawer open) | `420 × 740` px (or vertical scroll inside `380 × 500`) | `egui::ScrollArea::vertical()` wraps body between sticky `HeaderStatusBar` and sticky `DiagnosticsFooter` |
| High-DPI Windows Scaling (`100%–200%`) | `pixels_per_point` auto-bound from Win32 monitor DPI | Vector `egui` shapes & fonts scale crisply without clipping (`NFR-010`) |

## Accessibility

- **Contrast:** Verified by unit test `theme_accessibility.rs` asserting WCAG relative luminance contrast `≥ 4.5:1` for `text_primary` and `text_muted` against `bg_canvas` and `surface_card`.
- **Keyboard-first operation:** Visible `2 px` `color.accent_primary` focus stroke (`Visuals::selection.stroke`) on every focused widget; `Esc` closes open dropdowns or stops active `Mic Monitor` self-test.
- **No color-only status:** Tray icons and `StatusBadge` pills pair distinct geometry/text (`Active`, `Bypassed`, `Device Lost`, `Loop Blocked`) with color.
- **AccessKit:** Keep `eframe`'s built-in Windows `accesskit` feature enabled so Windows Narrator / screen readers inspect control labels and button states.

## Theming and localization

- **Theme:** Studio Dark default (optimized for low eye strain alongside Discord, Teams, Zoom, and IDEs).
- **String centralization:** All user-visible labels, tooltips, and error messages live in `crates/noisex-app/src/strings.rs` (`en-US` in MVP) with `~25%` horizontal flex room in horizontal rows for future R2+ localization.

## Content and microcopy rules

- **Actionable error pattern:** `[What happened] — [What to do next]` (e.g., *"Bidirectional mode requires two separate virtual cables — select a second cable such as VB-Cable B for Inbound input."*).
- **Button verbs:** Use concrete action labels (`Start Engine`, `Stop Engine`, `Test Mic`, `Stop Test`, `Refresh Devices`), never vague `"Submit"`, `"Apply"`, or `"OK"`.
