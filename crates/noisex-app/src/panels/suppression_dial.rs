use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::theme::{lerp_color, DesignTokens};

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
    let radius = rect.width() / 2.0 - 12.0;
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

    // Paint: track arc, gradient-filled value arc (sky -> emerald), knob.
    let painter = ui.painter();
    let track_stroke = Stroke::new(9.0, DesignTokens::SURFACE_ELEVATED);
    let steps = 48_u32;
    for i in 0..steps {
        let a0 = DIAL_MIN_DEG + (DIAL_MAX_DEG - DIAL_MIN_DEG) * (i as f32 / steps as f32);
        let a1 = DIAL_MIN_DEG + (DIAL_MAX_DEG - DIAL_MIN_DEG) * ((i + 1) as f32 / steps as f32);
        painter.line_segment(
            [
                polar_point(centre, radius, a0),
                polar_point(centre, radius, a1),
            ],
            track_stroke,
        );
        let frac = i as f32 / steps as f32;
        if frac <= *value_pct / 100.0 {
            let color = lerp_color(
                DesignTokens::DIAL_ARC_START,
                DesignTokens::DIAL_ARC_END,
                frac,
            );
            painter.line_segment(
                [
                    polar_point(centre, radius, a0),
                    polar_point(centre, radius, a1),
                ],
                Stroke::new(9.0, color),
            );
        }
    }
    let knob = polar_point(centre, radius, value_to_angle_deg(*value_pct / 100.0));
    painter.circle_filled(knob, 7.0, DesignTokens::TEXT_PRIMARY);
    painter.circle_stroke(knob, 7.0, Stroke::new(2.0, DesignTokens::SURFACE_CARD));

    // Centre Start/Stop button overlaid in the same rect (real Button: focus semantics free).
    let centre_rect = Rect::from_center_size(centre, Vec2::new(66.0, 28.0));
    let label_color = if centre_enabled {
        DesignTokens::TEXT_PRIMARY
    } else {
        DesignTokens::TEXT_MUTED
    };
    let btn = ui.put(
        centre_rect,
        egui::Button::new(RichText::new(centre_label).color(label_color).small())
            .corner_radius(DesignTokens::RADIUS_PILL),
    );
    let centre_clicked = centre_enabled && btn.clicked();

    // Numeric readout under the centre button is the text equivalent of the arc.
    ui.painter().text(
        Pos2::new(centre.x, centre.y + 26.0),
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
