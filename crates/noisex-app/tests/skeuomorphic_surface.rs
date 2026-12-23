use noisex_app::panels::skeuo::{power_button_state, toggle_state_label};
use noisex_app::theme::{contrast_ratio, DesignTokens};

#[test]
fn test_toggle_state_labels_pair_text_with_switch_position() {
    assert_eq!(toggle_state_label(true), "ON");
    assert_eq!(toggle_state_label(false), "OFF");
    assert_ne!(toggle_state_label(true), toggle_state_label(false));
}

#[test]
fn test_power_button_off_state_is_desaturated_and_labeled() {
    let (running_label, running_fill) = power_button_state(true, true);
    let (stopped_label, stopped_fill) = power_button_state(false, true);
    let (disabled_label, disabled_fill) = power_button_state(false, false);

    // State is text (Stop vs Start), never the red fill alone.
    assert_ne!(running_label, stopped_label);
    assert!(running_label.contains("Stop"));
    assert!(stopped_label.contains("Start"));
    assert_eq!(disabled_label, stopped_label);

    // Running = saturated red; stopped = desaturated; disabled = panel grey.
    assert_eq!(running_fill, DesignTokens::POWER_RED);
    assert_eq!(stopped_fill, DesignTokens::POWER_OFF);
    assert_eq!(disabled_fill, DesignTokens::SKEUO_SURFACE_LO);
    assert_ne!(running_fill, stopped_fill);
}

#[test]
fn test_led_cyan_on_dark_bezel_meets_nontext_contrast() {
    for bezel in [DesignTokens::BEZEL_DARK, DesignTokens::RECESSED_DARK] {
        let ratio = contrast_ratio(DesignTokens::LED_CYAN, bezel);
        assert!(
            ratio >= 4.5,
            "LED cyan on dark bezel must reach AA non-text contrast, got {ratio:.2}:1"
        );
    }
}

#[test]
fn test_status_text_on_light_panel_meets_aa() {
    let surfaces = [
        ("bg_canvas", DesignTokens::BG_CANVAS),
        ("surface_card", DesignTokens::SURFACE_CARD),
        ("surface_elevated", DesignTokens::SURFACE_ELEVATED),
    ];
    let texts = [
        ("text_primary", DesignTokens::TEXT_PRIMARY),
        ("text_muted", DesignTokens::TEXT_MUTED),
        ("status_active", DesignTokens::STATUS_ACTIVE),
        ("status_warning", DesignTokens::STATUS_WARNING),
        ("status_danger", DesignTokens::STATUS_DANGER),
        ("accent_primary", DesignTokens::ACCENT_PRIMARY),
    ];
    for (fg_name, fg) in texts {
        for (bg_name, bg) in surfaces {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 4.5,
                "{fg_name} on {bg_name} must meet WCAG AA text contrast, got {ratio:.2}:1"
            );
        }
    }
}
