use eframe::egui::{Key, Pos2};

use noisex_app::panels::dsp_card::profile_card_label;
use noisex_app::panels::header::bypass_card_label;
use noisex_app::panels::routing_card::mode_card_label;
use noisex_app::panels::suppression_dial::{
    angle_to_value, apply_keyboard_step, key_step_delta, pointer_angle_deg, value_to_angle_deg,
};
use noisex_app::{MainCompactWindow, SingleInstanceGuard};
use noisex_audio::MockAudioBackend;
use noisex_core::{EngineController, PipelineMode};
use noisex_dsp::DenoiserProfile;

#[test]
fn test_dial_value_angle_mapping_roundtrip_0_100() {
    for v in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let angle = value_to_angle_deg(v);
        let back = angle_to_value(angle);
        assert!(
            (back - v).abs() < 1.0e-4,
            "dial roundtrip failed: v={v} angle={angle} back={back}"
        );
    }
    // Endpoints and clamping.
    assert_eq!(value_to_angle_deg(0.0), -135.0);
    assert_eq!(value_to_angle_deg(1.0), 135.0);
    assert_eq!(value_to_angle_deg(2.0), 135.0);
    assert_eq!(angle_to_value(-179.0), 0.0);
    assert_eq!(angle_to_value(179.0), 1.0);

    // Pointer position → angle → value roundtrip around a centre.
    let centre = Pos2::new(100.0, 100.0);
    for v in [0.1_f32, 0.5, 0.9] {
        let rad = value_to_angle_deg(v).to_radians();
        let point = Pos2::new(
            centre.x + 40.0 * rad.sin(),
            centre.y - 40.0 * rad.cos(),
        );
        let angle = pointer_angle_deg(centre, point);
        let back = angle_to_value(angle);
        assert!(
            (back - v).abs() < 1.0e-3,
            "pointer roundtrip failed: v={v} angle={angle} back={back}"
        );
    }
}

#[test]
fn test_dial_keyboard_steps_plus1_plus5() {
    assert_eq!(key_step_delta(Key::ArrowUp, false), Some(1));
    assert_eq!(key_step_delta(Key::ArrowRight, false), Some(1));
    assert_eq!(key_step_delta(Key::ArrowDown, false), Some(-1));
    assert_eq!(key_step_delta(Key::ArrowLeft, false), Some(-1));
    assert_eq!(key_step_delta(Key::ArrowUp, true), Some(5));
    assert_eq!(key_step_delta(Key::ArrowDown, true), Some(-5));
    assert_eq!(key_step_delta(Key::Escape, false), None);

    assert_eq!(apply_keyboard_step(50.0, Key::ArrowUp, false), 51.0);
    assert_eq!(apply_keyboard_step(50.0, Key::ArrowUp, true), 55.0);
    assert_eq!(apply_keyboard_step(50.0, Key::ArrowDown, true), 45.0);
    // Clamped at both ends of 0..100.
    assert_eq!(apply_keyboard_step(99.0, Key::ArrowUp, true), 100.0);
    assert_eq!(apply_keyboard_step(2.0, Key::ArrowDown, true), 0.0);
    assert_eq!(apply_keyboard_step(42.0, Key::Escape, false), 42.0);
}

#[test]
fn test_selected_card_state_is_text_not_color_only() {
    let eco_on = profile_card_label(DenoiserProfile::Eco, true);
    let eco_off = profile_card_label(DenoiserProfile::Eco, false);
    assert!(eco_on.contains("ON"), "selected Eco card must say ON: {eco_on}");
    assert!(!eco_off.contains("ON"), "unselected Eco card: {eco_off}");
    assert_ne!(eco_on, eco_off);
    assert!(
        profile_card_label(DenoiserProfile::Max, true).contains("ON")
    );

    let mode_on = mode_card_label(PipelineMode::Bidirectional, true);
    let mode_off = mode_card_label(PipelineMode::Bidirectional, false);
    assert!(mode_on.contains("ON"), "selected mode card must say ON: {mode_on}");
    assert!(!mode_off.contains("ON"), "unselected mode card: {mode_off}");
    assert_ne!(mode_on, mode_off);

    // Bypass card label always carries textual On/Off state.
    assert!(bypass_card_label(true).contains("On"));
    assert!(bypass_card_label(false).contains("Off"));
    assert_ne!(bypass_card_label(true), bypass_card_label(false));
}

#[test]
fn test_hidden_tray_zero_repaints_preserved() {
    let dir = tempfile::tempdir().expect("tempdir");
    let guard_dir = dir.path().join("noiseX-instance");
    let guard = SingleInstanceGuard::acquire(&guard_dir).expect("guard");
    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        dir.path().join("config.toml"),
    );
    let mut window = MainCompactWindow::new(handle);
    window.set_instance_guard(guard);

    window.window_visible = false;
    assert!(!window.should_draw());
    let draws = window.draw_count();
    window.on_hidden_tick();
    assert_eq!(
        window.draw_count(),
        draws,
        "NFR-005 violated: hidden tick must not draw after reskin"
    );
}
