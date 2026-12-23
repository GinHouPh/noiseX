use eframe::egui::{
    Align2, Color32, FontId, Key, Painter, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo,
};

use crate::strings;
use crate::theme::{lerp_color, DesignTokens};

/// Vertical gradient strips between `top` and `bottom` over `rect` (`CR-008` material
/// stand-in for CSS gradients; painted only while the window is visible).
fn paint_v_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let steps = 16_u32;
    let strip_h = rect.height() / steps as f32;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let y0 = rect.top() + strip_h * i as f32;
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), y0),
                Pos2::new(rect.right(), y0 + strip_h + 1.0),
            ),
            0.0,
            lerp_color(top, bottom, t),
        );
    }
}

fn bevel_rect(painter: &Painter, rect: Rect, radius: f32, fill: Color32) {
    // Soft offset shadow, then the face, then light top/left + dark bottom/right edges.
    let shadow = Rect::from_min_size(rect.min + Vec2::new(2.0, 3.0), rect.size());
    painter.rect_filled(shadow, radius, Color32::from_rgba_unmultiplied(0, 0, 0, 70));
    painter.rect_filled(rect, radius, fill);
    let light = Color32::from_rgba_unmultiplied(255, 255, 255, 160);
    let dark = Color32::from_rgba_unmultiplied(0, 0, 0, 90);
    painter.line_segment(
        [
            rect.left_top() + Vec2::new(radius, 0.5),
            rect.right_top() + Vec2::new(-radius, 0.5),
        ],
        Stroke::new(1.0, light),
    );
    painter.line_segment(
        [
            rect.left_bottom() + Vec2::new(radius, -0.5),
            rect.right_bottom() + Vec2::new(-radius, -0.5),
        ],
        Stroke::new(1.0, dark),
    );
}

/// Glowing status LED (`CR-008`): bright cyan core is decoration on the dark pill
/// behind the status text — the text next to it carries the meaning (`NFR-010`).
pub fn status_led(ui: &mut Ui, on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    let painter = ui.painter();
    let centre = rect.center();
    if on {
        painter.circle_filled(
            centre,
            6.5,
            Color32::from_rgba_unmultiplied(0x35, 0xE4, 0xD2, 55),
        );
        painter.circle_filled(
            centre,
            4.5,
            Color32::from_rgba_unmultiplied(0x35, 0xE4, 0xD2, 120),
        );
        painter.circle_filled(centre, 3.0, DesignTokens::LED_CYAN);
    } else {
        painter.circle_filled(centre, 3.2, DesignTokens::SKEUO_SURFACE_LO);
        painter.circle_stroke(centre, 3.2, Stroke::new(1.0, DesignTokens::TEXT_MUTED));
    }
    response
}

/// Track text for a toggle state (`CR-008`): the switch position is always mirrored
/// as `ON`/`OFF` text, never knob position or color alone.
#[must_use]
pub const fn toggle_state_label(on: bool) -> &'static str {
    if on {
        strings::LABEL_CARD_ON
    } else {
        strings::LABEL_CARD_OFF
    }
}

/// Pill toggle switch (`CR-008`, reference `.toggle`): fixed recessed track, moving knob,
/// state always shown as `ON`/`OFF` text opposite the knob. Returns `true` when toggled.
pub fn toggle_switch(ui: &mut Ui, on: &mut bool, enabled: bool, label: &str) -> bool {
    let size = Vec2::new(84.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if enabled && response.clicked() {
        *on = !*on;
    }
    if enabled && response.has_focus() {
        let pressed = ui.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::Enter));
        if pressed {
            *on = !*on;
        }
    }
    let painter = ui.painter();
    // Outer pill (light metal) + recessed dark track inset by 4px.
    paint_v_gradient(
        painter,
        rect,
        Color32::from_rgb(0xD4, 0xD4, 0xD4),
        Color32::from_rgb(0x88, 0x88, 0x88),
    );
    painter.rect_stroke(
        rect,
        17.0,
        Stroke::new(1.0, DesignTokens::SKEUO_SURFACE_LO),
        StrokeKind::Inside,
    );
    let track = rect.shrink(4.0);
    paint_v_gradient(
        painter,
        track,
        DesignTokens::RECESSED_DARK,
        Color32::from_rgb(0x77, 0x77, 0x77),
    );
    painter.rect_stroke(
        track,
        13.0,
        Stroke::new(1.0, Color32::from_rgb(0x22, 0x22, 0x22)),
        StrokeKind::Inside,
    );

    let knob_r = 11.0;
    let knob_x = if *on {
        rect.left() + 16.0
    } else {
        rect.right() - 16.0
    };
    let knob_centre = Pos2::new(knob_x, rect.center().y);
    painter.circle_filled(
        knob_centre + Vec2::new(1.0, 2.0),
        knob_r,
        Color32::from_rgba_unmultiplied(0, 0, 0, 90),
    );
    painter.circle_filled(knob_centre, knob_r, DesignTokens::ROTOR_LIGHT);
    painter.circle_stroke(
        knob_centre,
        knob_r,
        Stroke::new(1.0, DesignTokens::SKEUO_SURFACE_LO),
    );
    painter.circle_filled(
        knob_centre + Vec2::new(-3.0, -4.0),
        3.5,
        Color32::from_rgba_unmultiplied(255, 255, 255, 180),
    );

    let (state_color, text_x) = if *on {
        (DesignTokens::LED_CYAN, rect.right() - 22.0)
    } else {
        (Color32::from_rgb(0xE2, 0xE2, 0xE2), rect.left() + 22.0)
    };
    let state_text = toggle_state_label(*on);
    painter.text(
        Pos2::new(text_x, rect.center().y),
        Align2::CENTER_CENTER,
        state_text,
        FontId::proportional(11.0),
        if enabled {
            state_color
        } else {
            DesignTokens::TEXT_MUTED
        },
    );

    response.clone().on_hover_text(label.to_string());
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *on, label));
    response.changed()
}

/// Raised transport key (`CR-008`, reference `.transport .key`): bevelled metal keycap;
/// `selected` adds a cyan inner border *plus* the caller's text state.
pub fn transport_key(
    ui: &mut Ui,
    label: &str,
    selected: bool,
    enabled: bool,
    danger: bool,
    tooltip: &str,
) -> bool {
    let text_w = ui
        .painter()
        .layout_no_wrap(
            label.to_string(),
            FontId::proportional(DesignTokens::FONT_SIZE_BODY),
            Color32::TRANSPARENT,
        )
        .size()
        .x;
    let size = Vec2::new(text_w + 24.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut clicked = enabled && response.clicked();
    if enabled && response.has_focus() {
        let pressed = ui.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::Enter));
        clicked |= pressed;
    }
    let painter = ui.painter();
    let fill = if danger && enabled {
        DesignTokens::POWER_RED
    } else if enabled {
        DesignTokens::SURFACE_CARD
    } else {
        Color32::from_rgb(0xB0, 0xB0, 0xB0)
    };
    bevel_rect(painter, rect, 8.0, fill);
    if selected {
        painter.rect_stroke(
            rect.shrink(2.5),
            6.0,
            Stroke::new(2.0, DesignTokens::LED_CYAN),
            StrokeKind::Inside,
        );
    }
    let text_color = if danger && enabled {
        Color32::WHITE
    } else if enabled {
        DesignTokens::TEXT_PRIMARY
    } else {
        DesignTokens::TEXT_MUTED
    };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(DesignTokens::FONT_SIZE_BODY),
        text_color,
    );
    response.clone().on_hover_text(tooltip.to_string());
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, selected, label));
    clicked
}

/// Pure power-button state (`CR-008`): fill colour + text label for the dial centre.
/// Running = saturated red + `Stop`; stopped = desaturated + `Start` (never color alone).
#[must_use]
pub fn power_button_state(running: bool, enabled: bool) -> (&'static str, Color32) {
    match (running, enabled) {
        (true, true) => (strings::LABEL_STOP_ENGINE, DesignTokens::POWER_RED),
        (true, false) => (strings::LABEL_STOP_ENGINE, DesignTokens::POWER_OFF),
        (false, true) => (strings::LABEL_START_ENGINE, DesignTokens::POWER_OFF),
        (false, false) => (strings::LABEL_START_ENGINE, DesignTokens::SKEUO_SURFACE_LO),
    }
}
