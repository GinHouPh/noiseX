use eframe::egui::{Color32, Context, FontId, Stroke, TextStyle, Visuals};

/// Studio Dark design tokens (`contracts/design_system.md`). All text/surface pairs meet
/// WCAG 2.2 AA (`NFR-010`); status is always paired with text/icon labels, never color alone.
pub struct DesignTokens;

impl DesignTokens {
    pub const BG_CANVAS: Color32 = Color32::from_rgb(0x11, 0x14, 0x18);
    pub const SURFACE_CARD: Color32 = Color32::from_rgb(0x1A, 0x1F, 0x26);
    pub const SURFACE_ELEVATED: Color32 = Color32::from_rgb(0x24, 0x2B, 0x35);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x32, 0x3B, 0x48);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF1, 0xF5, 0xF9);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9C, 0xA8, 0xB8);
    pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(0x38, 0xBD, 0xF8);
    pub const STATUS_ACTIVE: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
    pub const STATUS_WARNING: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);
    pub const STATUS_DANGER: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);

    // Studio Dark Evolved (`CR-006`): decorative canvas gradient + dial arc.
    pub const BG_GRADIENT_START: Color32 = Self::SURFACE_ELEVATED;
    pub const BG_GRADIENT_END: Color32 = Self::BG_CANVAS;
    pub const DIAL_ARC_START: Color32 = Self::ACCENT_PRIMARY;
    pub const DIAL_ARC_END: Color32 = Self::STATUS_ACTIVE;

    pub const SPACE_XS: f32 = 4.0;
    pub const SPACE_SM: f32 = 8.0;
    pub const SPACE_MD: f32 = 12.0;
    pub const SPACE_LG: f32 = 16.0;

    pub const RADIUS_SM: f32 = 4.0;
    pub const RADIUS_MD: f32 = 8.0;
    pub const RADIUS_LG: f32 = 16.0;
    pub const RADIUS_PILL: f32 = 999.0;

    pub const FONT_SIZE_BODY: f32 = 13.5;
    pub const FONT_SIZE_HEADING: f32 = 15.5;
    pub const FONT_SIZE_CAPTION: f32 = 11.5;
}

/// Computes the WCAG 2.x relative-luminance contrast ratio between two sRGB colors.
pub fn contrast_ratio(fg: Color32, bg: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        fn channel(v: u8) -> f32 {
            let s = (v as f32) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let l1 = luminance(fg);
    let l2 = luminance(bg);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Linear sRGB lerp between two colors (`t` clamped to `0.0..=1.0`).
#[must_use]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// Paints a decorative vertical gradient over `rect` (text never sits directly on it;
/// cards drawn afterwards carry their own opaque fills — `CR-006`).
pub fn paint_vertical_gradient(painter: &eframe::egui::Painter, rect: eframe::egui::Rect) {
    let steps = 24_u32;
    let strip_h = rect.height() / steps as f32;
    for i in 0..steps {
        let t = if steps <= 1 {
            0.0
        } else {
            i as f32 / (steps - 1) as f32
        };
        let color = lerp_color(
            DesignTokens::BG_GRADIENT_START,
            DesignTokens::BG_GRADIENT_END,
            t,
        );
        let y0 = rect.top() + strip_h * i as f32;
        let strip = eframe::egui::Rect::from_min_max(
            eframe::egui::pos2(rect.left(), y0),
            eframe::egui::pos2(rect.right(), y0 + strip_h + 1.0),
        );
        painter.rect_filled(strip, 0.0, color);
    }
}

/// Applies the Studio Dark theme tokens onto `ctx` (`egui::Style` / `Visuals`).
pub fn apply_studio_dark_theme(ctx: &Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = DesignTokens::BG_CANVAS;
    visuals.window_fill = DesignTokens::SURFACE_CARD;
    visuals.extreme_bg_color = DesignTokens::BG_CANVAS;
    visuals.faint_bg_color = DesignTokens::SURFACE_ELEVATED;
    visuals.widgets.noninteractive.bg_fill = DesignTokens::SURFACE_CARD;
    visuals.widgets.noninteractive.weak_bg_fill = DesignTokens::SURFACE_ELEVATED;
    visuals.widgets.inactive.bg_fill = DesignTokens::SURFACE_ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = DesignTokens::SURFACE_ELEVATED;
    visuals.widgets.hovered.bg_fill = DesignTokens::SURFACE_ELEVATED;
    visuals.selection.bg_fill = DesignTokens::ACCENT_PRIMARY;
    visuals.selection.stroke = Stroke::new(2.0, DesignTokens::ACCENT_PRIMARY);
    visuals.hyperlink_color = DesignTokens::ACCENT_PRIMARY;
    visuals.warn_fg_color = DesignTokens::STATUS_WARNING;
    visuals.error_fg_color = DesignTokens::STATUS_DANGER;

    let style = eframe::egui::Style {
        visuals,
        text_styles: [
            (
                TextStyle::Body,
                FontId::proportional(DesignTokens::FONT_SIZE_BODY),
            ),
            (
                TextStyle::Heading,
                FontId::proportional(DesignTokens::FONT_SIZE_HEADING),
            ),
            (
                TextStyle::Monospace,
                FontId::monospace(DesignTokens::FONT_SIZE_CAPTION + 0.5),
            ),
            (
                TextStyle::Button,
                FontId::proportional(DesignTokens::FONT_SIZE_BODY),
            ),
            (
                TextStyle::Small,
                FontId::proportional(DesignTokens::FONT_SIZE_CAPTION),
            ),
        ]
        .into_iter()
        .collect(),
        ..eframe::egui::Style::default()
    };
    ctx.set_style_of(eframe::egui::Theme::Dark, std::sync::Arc::new(style));
}
