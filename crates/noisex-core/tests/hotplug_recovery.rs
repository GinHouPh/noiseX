use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{AudioBackend, MockAudioBackend};
use noisex_core::{
    AppConfig, EndpointRef, EngineController, PipelineEndpointConfig, PipelineId, PipelineMode,
    PipelineStatus,
};

const PI_F32: f32 = core::f32::consts::PI;

fn sine_mono(frames: usize, freq: f32) -> Vec<f32> {
    (0..frames)
        .map(|n| 0.35 * (2.0 * PI_F32 * freq * (n as f32) / 48_000.0).sin())
        .collect()
}

fn configure_bidirectional(handle: &noisex_core::EngineHandle, mock: &MockAudioBackend) {
    let endpoints = mock.list_endpoints(None).expect("list");
    let find = |id: &str| {
        let info = endpoints
            .iter()
            .find(|e| e.device_id == id)
            .unwrap_or_else(|| panic!("{id} exists"));
        EndpointRef::from_info(info)
    };
    handle
        .set_pipeline_endpoints(
            PipelineId::OutboundTx,
            PipelineEndpointConfig {
                input_device: Some(find("wasapi-mic-default")),
                output_device: Some(find("wasapi-cable-a-render")),
                preferred_buffer_frames: Some(192),
            },
        )
        .expect("tx endpoints");
    handle
        .set_pipeline_endpoints(
            PipelineId::InboundRx,
            PipelineEndpointConfig {
                input_device: Some(find("wasapi-cable-b-capture")),
                output_device: Some(find("wasapi-headphones-default")),
                preferred_buffer_frames: Some(192),
            },
        )
        .expect("rx endpoints");
    handle
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect("bidirectional mode");
}

fn poll_until<F: Fn() -> bool>(timeout: Duration, cond: F) -> bool {
    let t0 = Instant::now();
    loop {
        if cond() {
            return true;
        }
        if t0.elapsed() >= timeout {
            return cond();
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn test_dr009_rx_fault_does_not_interrupt_tx() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::dual_cable_setup());
    let handle = EngineController::spawn(
        Box::new((*mock).clone()),
        dir.path().join("config.toml"),
    );
    configure_bidirectional(&handle, &mock);
    handle.start_engine().expect("start bidirectional");

    // Unplug RX headphones mid-call
    mock.trigger_device_disconnect("wasapi-headphones-default");

    let saw_rx_degraded = poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().inbound_rx.status
            == PipelineStatus::DegradedDeviceLost
    });
    assert!(saw_rx_degraded, "RX must enter degraded_device_lost within 250ms-ish poll");

    let snap = handle.read_telemetry_snapshot();
    assert_eq!(
        snap.outbound_tx.status,
        PipelineStatus::Running,
        "DR-009 violated: TX must keep running when RX device is lost"
    );

    handle.stop_engine().expect("stop");
}

#[test]
fn test_hotplug_reconnect_restores_running_within_3s_and_manual_stop_cancels() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::dual_cable_setup());
    let handle = EngineController::spawn(
        Box::new((*mock).clone()),
        dir.path().join("config.toml"),
    );
    configure_bidirectional(&handle, &mock);
    handle.start_engine().expect("start");

    // Disconnect TX mic, verify degraded, then reconnect and expect auto-resume <= 3s
    mock.trigger_device_disconnect("wasapi-mic-default");
    assert!(poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().outbound_tx.status
            == PipelineStatus::DegradedDeviceLost
    }));

    mock.reconnect_device("wasapi-mic-default");
    let recovered = poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().outbound_tx.status == PipelineStatus::Running
    });
    assert!(recovered, "TX must auto-reconnect to Running within 3s of replug");

    // Pump sine and verify processed audio flows again after recovery
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut buf = vec![0.0_f32; 480 * 2];
    let mut heard = false;
    for _ in 0..100 {
        mock.pull_synthetic_output("wasapi-cable-a-render", &mut buf);
        if buf.iter().any(|s| s.abs() > 1.0e-4) {
            heard = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(heard, "recovered TX pipeline must deliver processed audio");

    // Manual stop while degraded cancels auto-reconnect permanently (US-007 Edge)
    mock.trigger_device_disconnect("wasapi-mic-default");
    assert!(poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().outbound_tx.status
            == PipelineStatus::DegradedDeviceLost
    }));
    handle.stop_engine().expect("manual stop");
    mock.reconnect_device("wasapi-mic-default");
    std::thread::sleep(Duration::from_millis(300));
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(
        snap.outbound_tx.status,
        PipelineStatus::Stopped,
        "manual Stop must cancel reconnect polling"
    );
    let _ = AppConfig::default();
}

#[test]
fn test_dr004_mic_monitor_tees_audio_and_autostops() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::dual_cable_setup());
    let handle = EngineController::spawn(
        Box::new((*mock).clone()),
        dir.path().join("config.toml"),
    );

    // Default first-run seeding sets TX mic + CABLE-A render and monitor -> headphones.
    handle.notify_ui_visibility(true);
    handle.set_mic_monitor(true, None).expect("mic monitor on");

    // Pump mic sine: monitor pipeline (mic -> headphones) must produce audible output.
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut buf = vec![0.0_f32; 480 * 2];
    let mut heard = false;
    for _ in 0..100 {
        mock.pull_synthetic_output("wasapi-headphones-default", &mut buf);
        if buf.iter().any(|s| s.abs() > 1.0e-4) {
            heard = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(heard, "Mic Monitor must tee processed TX audio to headphones");

    // 60s deterministic timeout auto-shutoff (DR-004)
    handle.advance_clock(Duration::from_secs(61));
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.mic_monitor_status, noisex_core::MicMonitorStatus::Off);

    // Re-enable, then hiding window to tray must also shut monitor off immediately
    handle.set_mic_monitor(true, None).expect("mic monitor on again");
    handle.notify_ui_visibility(false);
    let snap2 = handle.read_telemetry_snapshot();
    assert_eq!(snap2.mic_monitor_status, noisex_core::MicMonitorStatus::Off);

    // Enabling while hidden must be rejected
    let err = handle
        .set_mic_monitor(true, None)
        .expect_err("monitor while hidden must fail");
    assert_eq!(err.code.as_wire_str(), "ERR_MONITOR_REQUIRES_VISIBLE_UI");
}
