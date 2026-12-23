use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2};

use crate::panels::skeuo::power_button_state;
use crate::strings;
use crate::theme::DesignTokens;

/// Dial sweep: -135° (value 0) .. +135° (value 1), 0° pointing up, clockwise positive.
/// The bottom 90° is a dead zone clamped to the nearest end.
pub const DIAL_MIN_DEG: f32 = -135.0;
pub const DIAL_MAX_DEG: f32 = 135.0;

/// Maps a `0.0..=1.0` value to its dial angle in degrees (`0` = up, clockwise +).
#[must_use]
pub fn value_to_angle_deg(value: f32) -> f32 {
    let v = value.clamp(0.0, 1.0);
    DIAL_MIN_DEG + (DIAL_MAX_DEG - DIAL_MIN_DEG) * v
}

/// Maps a dial angle in degrees back to a `0.0..=1.0` value (dead zone clamped by sign).
#[must_use]
pub fn angle_to_value(angle_deg: f32) -> f32 {
    let clamped = angle_deg.clamp(DIAL_MIN_DEG, DIAL_MAX_DEG);
    ((clamped - DIAL_MIN_DEG) / (DIAL_MAX_DEG - DIAL_MIN_DEG)).clamp(0.0, 1.0)
}

/// Angle (degrees, 0 = up, clockwise +) of `point` relative to `centre`.
#[must_use]
pub fn pointer_angle_deg(centre: Pos2, point: Pos2) -> f32 {
    let d = point - centre;
    d.x.atan2(-d.y).to_degrees()
}

/// Keyboard step in percent for a key press; `Shift` multiplies by 5 (`CR-006`).
#[must_use]
pub fn key_step_delta(key: Key, shift: bool) -> Option<i32> {
    let base = match key {
        Key::ArrowUp | Key::ArrowRight => 1,
        Key::ArrowDown | Key::ArrowLeft => -1,
        _ => return None,
    };
    Some(if shift { base * 5 } else { base })
}

/// Applies a keyboard step to a `0..100` percentage, clamped.
#[must_use]
pub fn apply_keyboard_step(current_pct: f32, key: Key, shift: bool) -> f32 {
    match key_step_delta(key, shift) {
        Some(delta) => (current_pct + delta as f32).clamp(0.0, 100.0),
        None => current_pct,
    }
}

fn polar_point(centre: Pos2, radius: f32, angle_deg: f32) -> Pos2 {
    let rad = angle_deg.to_radians();
    Pos2::new(centre.x + radius * rad.sin(), centre.y - radius * rad.cos())
}

/// Outcome of showing the dial for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialOutcome {
    pub value_changed: bool,
    pub centre_clicked: bool,
}

/// Circular Suppression Strength dial (`CR-006`): drag or arrow keys set
/// `value_pct` (`0..100`); the centre button is Start/Stop. Semantics mirror
/// the retired horizontal slider exactly (callers persist via
/// `set_suppression_strength(pct / 100)`).
pub fn show(
    ui: &mut egui::Ui,
    value_pct: &mut f32,
    centre_label: &str,
    centre_enabled: bool,
) -> DialOutcome {
    let size = Vec2::splat(104.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let centre = rect.center();
    let old_pct = *value_pct;

    // Drag / click on the dial sets the value from the pointer angle.
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            *value_pct = angle_to_value(pointer_angle_deg(centre, pos)) * 100.0;
        }
    }
    // Keyboard: arrows ±1% (Shift ±5%), only while focused.
    if response.has_focus() {
        let (shift, pressed) = ui.input(|i| {
            let shift = i.modifiers.shift;
            let mut found = None;
            for key in [
                Key::ArrowUp,
                Key::ArrowDown,
                Key::ArrowLeft,
                Key::ArrowRight,
            ] {
                if i.key_pressed(key) {
                    found = Some(key);
                }
            }
            (shift, found)
        });
        if let Some(key) = pressed {
            *value_pct = apply_keyboard_step(*value_pct, key, shift);
        }
    }
    *value_pct = value_pct.clamp(0.0, 100.0);
    let changed = (*value_pct - old_pct).abs() > f32::EPSILON;

    // Paint (`CR-008` skeuomorphic rotary): fixed dark bezel + ticks, silver rotor whose
    // indicator alone turns with the value, red power centre. The value↔angle mapping,
    // drag and keyboard handling above are unchanged from `CR-006`.
    let painter = ui.painter();
    painter.circle_filled(
        centre + Vec2::new(3.0, 4.0),
        54.0,
        Color32::from_rgba_unmultiplied(0, 0, 0, 70),
    );
    painter.circle_filled(centre, 52.0, DesignTokens::BEZEL_DARK);
    // Bezel top-left highlight arc.
    let hi = Color32::from_rgba_unmultiplied(255, 255, 255, 70);
    for i in 0..14 {
        let a0 = -170.0 + 10.0 * i as f32;
        painter.line_segment(
            [
                polar_point(centre, 50.0, a0),
                polar_point(centre, 50.0, a0 + 10.0),
            ],
            Stroke::new(2.0, hi),
        );
    }
    // End + centre ticks on the fixed bezel.
    for tick_deg in [DIAL_MIN_DEG, 0.0, DIAL_MAX_DEG] {
        painter.circle_filled(
            polar_point(centre, 47.5, tick_deg),
            2.0,
            Color32::from_rgb(0xAA, 0xAA, 0xAA),
        );
    }
    // Rotor: layered silver discs + a single indicator toward the current angle.
    painter.circle_filled(centre, 43.0, DesignTokens::ROTOR_MID);
    painter.circle_filled(centre, 39.0, DesignTokens::ROTOR_LIGHT);
    painter.circle_filled(
        centre + Vec2::new(-11.0, -13.0),
        9.0,
        Color32::from_rgba_unmultiplied(255, 255, 255, 90),
    );
    painter.circle_stroke(
        centre,
        39.0,
        Stroke::new(1.0, DesignTokens::SKEUO_SURFACE_LO),
    );
    let angle = value_to_angle_deg(*value_pct / 100.0);
    painter.line_segment(
        [
            polar_point(centre, 27.0, angle),
            polar_point(centre, 36.0, angle),
        ],
        Stroke::new(3.5, DesignTokens::TEXT_PRIMARY),
    );

    // Centre power button (reference `.power`): saturated red while running,
    // desaturated while stopped; the Start/Stop text lives in the widget label.
    let running = centre_label == strings::LABEL_STOP_ENGINE;
    let (power_label, power_fill) = power_button_state(running, centre_enabled);
    painter.circle_filled(centre, 16.0, power_fill);
    painter.circle_stroke(centre, 16.0, Stroke::new(1.0, DesignTokens::RECESSED_DARK));
    let glyph = Color32::from_rgba_unmultiplied(255, 255, 255, 230);
    for i in 0..28 {
        let a0 = -50.0 + 10.0 * i as f32;
        painter.line_segment(
            [
                polar_point(centre, 8.5, a0),
                polar_point(centre, 8.5, a0 + 10.0),
            ],
            Stroke::new(2.0, glyph),
        );
    }
    painter.line_segment(
        [
            Pos2::new(centre.x, centre.y - 11.5),
            Pos2::new(centre.x, centre.y - 2.0),
        ],
        Stroke::new(2.5, glyph),
    );
    let centre_rect = Rect::from_center_size(centre, Vec2::new(36.0, 36.0));
    let btn = ui.interact(
        centre_rect,
        ui.scope_id().with("dial-power"),
        if centre_enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut centre_clicked = centre_enabled && btn.clicked();
    if centre_enabled && btn.has_focus() {
        centre_clicked |= ui.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::Enter));
    }
    btn.clone()
        .on_hover_text(power_label.to_string())
        .widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, centre_enabled, running, power_label)
        });

    // Numeric readout below the power centre is the text equivalent of the rotor angle.
    painter.text(
        Pos2::new(centre.x, centre.y + 31.0),
        Align2::CENTER_CENTER,
        format!("{value_pct:.0}%"),
        FontId::monospace(DesignTokens::FONT_SIZE_BODY),
        DesignTokens::TEXT_PRIMARY,
    );

    response
        .clone()
        .on_hover_text(format!("Suppression Strength: {value_pct:.0}%"));
    response.widget_info(|| {
        egui::WidgetInfo::slider(
            true,
            f64::from(*value_pct / 100.0),
            format!("{value_pct:.0}%"),
        )
    });

    DialOutcome {
        value_changed: changed,
        centre_clicked,
    }
}

/// Selected-card border stroke (`CR-006`): 2 px accent when selected, subtle otherwise.
#[must_use]
pub fn card_stroke(selected: bool) -> Stroke {
    if selected {
        Stroke::new(2.0, DesignTokens::ACCENT_PRIMARY)
    } else {
        Stroke::new(1.0, DesignTokens::BORDER_SUBTLE)
    }
}

/// Card frame fill for selected/unselected mode/profile cards.
#[must_use]
pub const fn card_fill(selected: bool) -> Color32 {
    if selected {
        DesignTokens::SURFACE_ELEVATED
    } else {
        DesignTokens::SURFACE_CARD
    }
}
