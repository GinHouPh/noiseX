use noisex_app::theme::{apply_studio_dark_theme, contrast_ratio, DesignTokens};
use noisex_app::{strings, EngineErrorCode};
use noisex_audio::{AudioEndpointInfo, AudioHostKind, EndpointDirection};

#[test]
fn test_nfr010_theme_text_tokens_meet_wcag_aa_contrast() {
    let pairs = [
        (
            "text_primary on bg_canvas",
            DesignTokens::TEXT_PRIMARY,
            DesignTokens::BG_CANVAS,
        ),
        (
            "text_primary on surface_card",
            DesignTokens::TEXT_PRIMARY,
            DesignTokens::SURFACE_CARD,
        ),
        (
            "text_muted on bg_canvas",
            DesignTokens::TEXT_MUTED,
            DesignTokens::BG_CANVAS,
        ),
        (
            "text_muted on surface_card",
            DesignTokens::TEXT_MUTED,
            DesignTokens::SURFACE_CARD,
        ),
    ];
    for (label, fg, bg) in pairs {
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= 4.5,
            "WCAG 2.2 AA violated for {label}: contrast {ratio:.2}:1 < 4.5:1"
        );
    }

    // Non-text status indicators must reach at least 3.0:1 against the canvas.
    for (label, fg) in [
        ("accent_primary", DesignTokens::ACCENT_PRIMARY),
        ("status_active", DesignTokens::STATUS_ACTIVE),
        ("status_warning", DesignTokens::STATUS_WARNING),
        ("status_danger", DesignTokens::STATUS_DANGER),
    ] {
        let ratio = contrast_ratio(fg, DesignTokens::BG_CANVAS);
        assert!(
            ratio >= 3.0,
            "WCAG non-text contrast violated for {label}: {ratio:.2}:1 < 3.0:1"
        );
    }
}

#[test]
fn test_cr006_evolved_tokens_meet_wcag_aa_contrast() {
    // Every text-on-surface pair involving the new Evolved tokens (CR-006).
    for (label, fg, bg) in [
        (
            "text_primary on gradient_start",
            DesignTokens::TEXT_PRIMARY,
            DesignTokens::BG_GRADIENT_START,
        ),
        (
            "text_primary on gradient_end",
            DesignTokens::TEXT_PRIMARY,
            DesignTokens::BG_GRADIENT_END,
        ),
        (
            "text_muted on gradient_start",
            DesignTokens::TEXT_MUTED,
            DesignTokens::BG_GRADIENT_START,
        ),
        (
            "text_muted on surface_elevated",
            DesignTokens::TEXT_MUTED,
            DesignTokens::SURFACE_ELEVATED,
        ),
    ] {
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= 4.5,
            "CR-006 WCAG AA violated for {label}: contrast {ratio:.2}:1 < 4.5:1"
        );
    }
    // Header accent strip endpoints are non-text indicators: >= 3.0:1 on the card surface.
    // CR-008: the bright CR-006 dial-arc colours now sit only on the dark bezel
    // (covered in `skeuomorphic_surface.rs`); on the light panel the strip uses the
    // dark accent/status variants asserted here.
    for (label, fg) in [
        ("accent_primary", DesignTokens::ACCENT_PRIMARY),
        ("status_active", DesignTokens::STATUS_ACTIVE),
    ] {
        let ratio = contrast_ratio(fg, DesignTokens::SURFACE_CARD);
        assert!(
            ratio >= 3.0,
            "CR-008 non-text contrast violated for {label}: {ratio:.2}:1 < 3.0:1"
        );
    }
    // Evolved geometry tokens.
    assert_eq!(DesignTokens::RADIUS_LG, 16.0);
    assert_eq!(DesignTokens::RADIUS_PILL, 999.0);
    assert_eq!(
        DesignTokens::BG_GRADIENT_START,
        DesignTokens::SURFACE_ELEVATED
    );
    assert_eq!(DesignTokens::BG_GRADIENT_END, DesignTokens::BG_CANVAS);
}

#[test]
fn test_theme_application_to_egui_context_does_not_panic() {
    let ctx = eframe::egui::Context::default();
    apply_studio_dark_theme(&ctx);
}

#[test]
fn test_strings_error_messages_cover_every_engine_error_code() {
    let all_codes = [
        EngineErrorCode::ErrMissingDevice,
        EngineErrorCode::ErrSingleCableBidirectional,
        EngineErrorCode::ErrFeedbackLoop,
        EngineErrorCode::ErrMultipleAsioDrivers,
        EngineErrorCode::ErrAsioUnavailable,
        EngineErrorCode::ErrEndpointOpenFailed,
        EngineErrorCode::ErrDeviceLost,
        EngineErrorCode::ErrMonitorOpenFailed,
        EngineErrorCode::ErrMonitorRequiresVisibleUi,
        EngineErrorCode::ErrPipelineNotRunning,
        EngineErrorCode::ErrConfigCorrupt,
        EngineErrorCode::ErrCliIo,
        EngineErrorCode::ErrInvalidWav,
    ];
    for code in all_codes {
        let msg = strings::error_message(code);
        assert!(!msg.is_empty(), "missing user-facing message for {code:?}");
        assert!(msg.len() >= 10, "message too terse for {code:?}: {msg}");
    }

    // Actionable guidance spot checks (design_system microcopy rule).
    assert!(
        strings::error_message(EngineErrorCode::ErrSingleCableBidirectional)
            .contains("two separate virtual cables")
    );
    assert!(
        strings::error_message(EngineErrorCode::ErrMonitorRequiresVisibleUi)
            .contains("noiseX window")
    );
}

#[test]
fn test_endpoint_label_badges_virtual_cables() {
    let cable = AudioEndpointInfo {
        device_id: "wasapi-cable-a-render".into(),
        display_name: "CABLE Input (VB-Audio Virtual Cable)".into(),
        host: AudioHostKind::Wasapi,
        direction: EndpointDirection::Output,
        default_sample_rate_hz: 48_000,
        max_channels: 2,
        is_default_os_device: false,
        is_virtual_cable: true,
        virtual_cable_group_key: Some("vb-cable-default".into()),
    };
    let label = noisex_app::panels::routing_card::endpoint_label(&cable);
    assert!(
        label.contains("[Virtual Cable]"),
        "label missing badge: {label}"
    );
    assert!(
        label.contains("48 kHz"),
        "label missing sample rate: {label}"
    );
}
