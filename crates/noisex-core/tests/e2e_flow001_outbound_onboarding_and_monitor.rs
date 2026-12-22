use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{
    AudioBackend, AudioEndpointInfo, AudioHostKind, EndpointDirection, MockAudioBackend,
};
use noisex_core::{EndpointRef, EngineController, MicMonitorStatus, PipelineMode, PipelineStatus};
use noisex_dsp::DenoiserProfile;

const PI_F32: f32 = core::f32::consts::PI;

fn sine_mono(frames: usize, freq: f32) -> Vec<f32> {
    (0..frames)
        .map(|n| 0.35 * (2.0 * PI_F32 * freq * (n as f32) / 48_000.0).sin())
        .collect()
}

fn find_ref(endpoints: &[AudioEndpointInfo], id: &str) -> EndpointRef {
    let info = endpoints
        .iter()
        .find(|e| e.device_id == id)
        .unwrap_or_else(|| panic!("{id} exists"));
    EndpointRef::from_info(info)
}

fn poll_pull_until_nonzero<F: FnMut(&mut [f32])>(
    mut pull: F,
    buf: &mut [f32],
    timeout: Duration,
) -> bool {
    let t0 = Instant::now();
    loop {
        pull(buf);
        if buf.iter().any(|s| s.abs() > 1.0e-4) {
            return true;
        }
        if t0.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn device_id_of(ep_ref: &Option<EndpointRef>) -> Option<String> {
    ep_ref.as_ref().map(|r| r.device_id.clone())
}

/// FLOW-001 Steps 1-4: first-run WF-004 seeding, one-click "Test Mic" with 60s and
/// window-close DR-004 auto-shutoff, Eco->Max + strength tuning, Bypass A/B, then
/// hide-to-tray with TX still streaming into the virtual cable.
#[test]
fn test_flow001_first_run_seeding_test_mic_tuning_and_hide_to_tray() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("config.toml");
    assert!(
        !cfg_path.exists(),
        "precondition: first launch, no config.toml"
    );
    let mock = Arc::new(MockAudioBackend::default_desktop_setup());
    let handle = EngineController::spawn(Box::new((*mock).clone()), cfg_path.clone());

    // Step 1 (WF-004): OutboundOnly seeded with default USB mic -> CABLE Input,
    // Mic Monitor output seeded to default headphones.
    let cfg = handle.current_config();
    assert_eq!(cfg.pipeline_mode, PipelineMode::OutboundOnly);
    assert_eq!(
        device_id_of(&cfg.outbound_tx.input_device).as_deref(),
        Some("wasapi-mic-default")
    );
    assert_eq!(
        device_id_of(&cfg.outbound_tx.output_device).as_deref(),
        Some("wasapi-cable-a-render")
    );
    assert_eq!(
        device_id_of(&cfg.mic_monitor_output).as_deref(),
        Some("wasapi-headphones-default")
    );
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Stopped
    );

    // Step 2: one-click "Test Mic" (<= 2 click budget, OBJ-005). Requires visible UI.
    handle.notify_ui_visibility(true);
    handle.set_mic_monitor(true, None).expect("Test Mic on");
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.mic_monitor_status, MicMonitorStatus::Active);
    assert!(
        snap.mic_monitor_remaining_secs > 59.0 && snap.mic_monitor_remaining_secs <= 60.0,
        "60s countdown must start at 60s, got {}",
        snap.mic_monitor_remaining_secs
    );

    // Self-audition tee delivers denoised mic audio to headphones.
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut mon_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-headphones-default", b),
        &mut mon_buf,
        Duration::from_secs(3)
    ));

    // Step 3: keep TX live, hot-swap Eco -> Max, strength 90%, Bypass A/B.
    handle.start_engine().expect("start outbound TX");
    handle.set_denoiser_profile(DenoiserProfile::Max);
    handle.set_suppression_strength(0.9);
    let cfg = handle.current_config();
    assert!(matches!(cfg.dsp.profile, DenoiserProfile::Max));
    assert!((cfg.dsp.suppression_strength - 0.9).abs() < 1.0e-6);

    handle.set_bypass(true).expect("bypass on");
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Bypassed
    );
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut tx_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx_buf,
        Duration::from_secs(3)
    ));
    handle.set_bypass(false).expect("bypass off");
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Running
    );

    // DR-004 60s auto-shutoff: still active at 59s, off after the 60s budget, banner set.
    handle.advance_clock(Duration::from_secs(59));
    assert_eq!(
        handle.read_telemetry_snapshot().mic_monitor_status,
        MicMonitorStatus::Active
    );
    handle.advance_clock(Duration::from_secs(2));
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.mic_monitor_status, MicMonitorStatus::Off);
    assert_eq!(snap.mic_monitor_remaining_secs, 0.0);
    assert!(snap.active_warning_banner.is_some());

    // Step 4: re-enable Test Mic, then window Close (X) hides to tray.
    handle.set_mic_monitor(true, None).expect("Test Mic again");
    assert_eq!(
        handle.read_telemetry_snapshot().mic_monitor_status,
        MicMonitorStatus::Active
    );
    handle.notify_ui_visibility(false);
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(
        snap.mic_monitor_status,
        MicMonitorStatus::Off,
        "DR-004: hiding the window must turn Mic Monitor off immediately"
    );
    assert_eq!(
        snap.outbound_tx.status,
        PipelineStatus::Running,
        "TX must keep streaming into CABLE Input while hidden in tray"
    );

    // Enabling Mic Monitor while hidden to tray must be rejected.
    let err = handle
        .set_mic_monitor(true, None)
        .expect_err("monitor while hidden must fail");
    assert_eq!(err.code.as_wire_str(), "ERR_MONITOR_REQUIRES_VISIBLE_UI");

    // Clean shutdown flushes config.toml (WF-004).
    handle.stop_engine().expect("stop");
    assert!(cfg_path.exists(), "config.toml must be persisted on stop");
}

/// FLOW-001 failure branches: (a) DR-002 blocks Mic Monitor rendering into the TX
/// virtual cable, (b) with zero virtual cables installed the TX start is blocked
/// but "Test Mic" still works (non-blocking VB-Cable hint branch).
#[test]
fn test_flow001_monitor_to_virtual_cable_blocked_and_no_cable_test_mic_still_works() {
    // (a) Monitor output = TX virtual cable => ERR_FEEDBACK_LOOP (DR-002).
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::default_desktop_setup());
    let endpoints = mock.list_endpoints(None).expect("list");
    let handle = EngineController::spawn(Box::new((*mock).clone()), dir.path().join("config.toml"));
    handle.notify_ui_visibility(true);
    let cable_out = find_ref(&endpoints, "wasapi-cable-a-render");
    let err = handle
        .set_mic_monitor(true, Some(cable_out))
        .expect_err("monitor into TX virtual cable must be blocked");
    assert_eq!(err.code.as_wire_str(), "ERR_FEEDBACK_LOOP");
    assert_eq!(
        handle.read_telemetry_snapshot().mic_monitor_status,
        MicMonitorStatus::Off
    );
    handle.stop_engine().expect("stop a");

    // (b) No virtual cables: TX output stays unseeded, engine start is blocked,
    // but one-click Test Mic to physical headphones still succeeds.
    let dir2 = tempfile::tempdir().expect("tempdir2");
    let endpoints2 = vec![
        MockAudioBackend::make_endpoint(
            "wasapi-mic-default",
            "Microphone (USB Condenser Mic)",
            AudioHostKind::Wasapi,
            EndpointDirection::Input,
            48_000,
            1,
            true,
        ),
        MockAudioBackend::make_endpoint(
            "wasapi-headphones-default",
            "Headphones (Realtek High Definition Audio)",
            AudioHostKind::Wasapi,
            EndpointDirection::Output,
            48_000,
            2,
            true,
        ),
    ];
    let mock2 = Arc::new(MockAudioBackend::with_endpoints(endpoints2, false));
    let handle2 =
        EngineController::spawn(Box::new((*mock2).clone()), dir2.path().join("config.toml"));
    let cfg2 = handle2.current_config();
    assert!(cfg2.outbound_tx.output_device.is_none());
    assert_eq!(
        device_id_of(&cfg2.mic_monitor_output).as_deref(),
        Some("wasapi-headphones-default")
    );
    let start_err = handle2
        .start_engine()
        .expect_err("TX start without virtual cable must be blocked");
    assert_eq!(start_err.code.as_wire_str(), "ERR_MISSING_DEVICE");

    handle2.notify_ui_visibility(true);
    handle2
        .set_mic_monitor(true, None)
        .expect("Test Mic must still work with 0 virtual cables");
    assert_eq!(
        handle2.read_telemetry_snapshot().mic_monitor_status,
        MicMonitorStatus::Active
    );
    mock2.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock2.pull_synthetic_output("wasapi-headphones-default", b),
        &mut buf,
        Duration::from_secs(3)
    ));
    handle2.stop_engine().expect("stop b");
}
