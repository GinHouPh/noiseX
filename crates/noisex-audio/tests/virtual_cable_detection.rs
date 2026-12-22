use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use noisex_audio::{
    detect_virtual_cable_group, AudioBackend, AudioBackendError, AudioHostKind, CpalAudioBackend,
    MmcssGuard, MockAudioBackend, StreamOpenParams,
};

#[test]
fn test_us005_virtual_cable_heuristic_pairs_capture_and_render_endpoints() {
    // Standard single VB-Cable pair
    let vb_in = detect_virtual_cable_group("CABLE Input (VB-Audio Virtual Cable)");
    let vb_out = detect_virtual_cable_group("CABLE Output (VB-Audio Virtual Cable)");
    assert_eq!(vb_in.as_deref(), Some("vb-cable-default"));
    assert_eq!(vb_in, vb_out);

    // VB-Cable A + B distinct pairs (for Bidirectional DR-001)
    let a_in = detect_virtual_cable_group("CABLE-A Input (VB-Audio Cable A)");
    let a_out = detect_virtual_cable_group("CABLE-A Output (VB-Audio Cable A)");
    let b_in = detect_virtual_cable_group("CABLE-B Input (VB-Audio Cable B)");
    let b_out = detect_virtual_cable_group("CABLE-B Output (VB-Audio Cable B)");
    assert_eq!(a_in.as_deref(), Some("vb-cable-a"));
    assert_eq!(a_in, a_out);
    assert_eq!(b_in.as_deref(), Some("vb-cable-b"));
    assert_eq!(b_in, b_out);
    assert_ne!(a_in, b_in);

    // Eugene Muzychenko Virtual Audio Cable (VAC) & Voicemeeter
    assert_eq!(
        detect_virtual_cable_group("Line 1 (Virtual Audio Cable)").as_deref(),
        Some("vac-line-1")
    );
    assert_eq!(
        detect_virtual_cable_group("Line 2 (Virtual Audio Cable)").as_deref(),
        Some("vac-line-2")
    );
    assert_eq!(
        detect_virtual_cable_group("VoiceMeeter Input (VB-Audio VoiceMeeter VAIO)").as_deref(),
        Some("voicemeeter-vaio")
    );
    assert_eq!(
        detect_virtual_cable_group("VoiceMeeter Aux Output (VB-Audio VoiceMeeter AUX VAIO)")
            .as_deref(),
        Some("voicemeeter-aux")
    );

    // Physical microphones, headsets, and XLR interfaces must NOT be badged as virtual cables
    assert!(detect_virtual_cable_group("Microphone (USB Condenser Mic)").is_none());
    assert!(detect_virtual_cable_group("Headphones (Realtek High Definition Audio)").is_none());
    assert!(detect_virtual_cable_group("Analogue 1 + 2 (Focusrite USB Audio)").is_none());
}

#[test]
fn test_us005_cpal_backend_wasapi_enumeration_and_unavailable_asio_guard() {
    let backend = CpalAudioBackend::new();

    // WASAPI enumeration must succeed cleanly on Windows even if 0 physical devices are plugged in.
    let wasapi_devices = backend
        .list_endpoints(Some(AudioHostKind::Wasapi))
        .expect("WASAPI device enumeration must succeed on Windows");
    for ep in &wasapi_devices {
        assert_eq!(ep.host, AudioHostKind::Wasapi);
        assert!(!ep.device_id.is_empty());
        assert!(ep.default_sample_rate_hz >= 8_000);
        assert!(ep.max_channels >= 1);
    }

    // Negative AC (`US-005` / `SPK-003`): When compiled without `--features asio`, requesting ASIO
    // returns `AudioBackendError::AsioUnavailable` rather than crashing COM initialization.
    if !cfg!(feature = "asio") {
        let asio_res = backend.list_endpoints(Some(AudioHostKind::Asio));
        assert_eq!(asio_res, Err(AudioBackendError::AsioUnavailable));
    }
}

#[test]
fn test_mock_backend_stream_callbacks_and_hot_unplug_error_injection() {
    let mock = MockAudioBackend::default_desktop_setup();
    let captured_frames = Arc::new(AtomicUsize::new(0));
    let error_fired = Arc::new(AtomicBool::new(false));

    let cap_clone = Arc::clone(&captured_frames);
    let err_clone = Arc::clone(&error_fired);

    let params = StreamOpenParams {
        host: AudioHostKind::Wasapi,
        device_id: "wasapi-mic-default".to_string(),
        display_name: "Microphone (USB Condenser Mic)".to_string(),
        preferred_buffer_frames: 192,
        asio_channel_index: None,
    };

    let stream = mock
        .open_input_stream(
            &params,
            Box::new(move |samples, channels| {
                let frames = samples.len() / (channels.max(1) as usize);
                cap_clone.fetch_add(frames, Ordering::Relaxed);
            }),
            Box::new(move |_err_msg| {
                err_clone.store(true, Ordering::Relaxed);
            }),
        )
        .expect("open mock input stream");

    assert_eq!(stream.negotiated().sample_rate_hz, 48_000);
    assert_eq!(stream.negotiated().buffer_frames, 192);

    mock.pump_synthetic_input("wasapi-mic-default", &[0.1_f32; 192]);
    assert_eq!(captured_frames.load(Ordering::Relaxed), 192);

    mock.trigger_device_disconnect("wasapi-mic-default");
    assert!(
        error_fired.load(Ordering::Relaxed),
        "disconnecting active mock endpoint must invoke stream error callback"
    );
}

#[test]
fn test_mmcss_pro_audio_guard_lifecycle() {
    let guard = MmcssGuard::enter_pro_audio();
    drop(guard);
}
