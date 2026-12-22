use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{AudioBackend, AudioEndpointInfo, MockAudioBackend};
use noisex_core::{
    EndpointRef, EngineController, PipelineEndpointConfig, PipelineId, PipelineMode, PipelineStatus,
};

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

fn pair(
    endpoints: &[AudioEndpointInfo],
    input_id: &str,
    output_id: &str,
) -> PipelineEndpointConfig {
    PipelineEndpointConfig {
        input_device: Some(find_ref(endpoints, input_id)),
        output_device: Some(find_ref(endpoints, output_id)),
        preferred_buffer_frames: Some(192),
    }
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

/// FLOW-004: Bidirectional call running hidden in the system tray; USB RX headset
/// unplugs mid-call (DR-009: RX degraded, TX untouched), replug auto-recovers via
/// the 2s watcher, tray Bypass toggles both pipelines, and tray Quit (engine stop)
/// tears down cleanly with config flushed.
#[test]
fn test_flow004_mid_call_disconnect_recovers_and_tray_bypass_quit_is_clean() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("config.toml");
    let mock = Arc::new(MockAudioBackend::dual_cable_setup());
    let endpoints = mock.list_endpoints(None).expect("list");
    let handle = EngineController::spawn(Box::new((*mock).clone()), cfg_path.clone());
    handle
        .set_pipeline_endpoints(
            PipelineId::OutboundTx,
            pair(&endpoints, "wasapi-mic-default", "wasapi-cable-a-render"),
        )
        .expect("tx endpoints");
    handle
        .set_pipeline_endpoints(
            PipelineId::InboundRx,
            pair(
                &endpoints,
                "wasapi-cable-b-capture",
                "wasapi-headphones-default",
            ),
        )
        .expect("rx endpoints");
    handle
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect("bidirectional");
    handle.start_engine().expect("start bidirectional");

    // Window hidden to tray for the whole call (FLOW-004 precondition).
    handle.notify_ui_visibility(false);
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Running);
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Running);

    // Step 1: USB RX headset unplugs mid-call. RX degrades quickly; TX keeps running.
    mock.trigger_device_disconnect("wasapi-headphones-default");
    let saw_rx_degraded = poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().inbound_rx.status == PipelineStatus::DegradedDeviceLost
    });
    assert!(
        saw_rx_degraded,
        "RX must enter degraded_device_lost on unplug"
    );
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(
        snap.outbound_tx.status,
        PipelineStatus::Running,
        "DR-009: TX outbound speech must not drop when RX device is lost"
    );

    // TX audio still flows to CABLE-A while RX is degraded.
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut tx_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx_buf,
        Duration::from_secs(3)
    ));

    // Step 2: headset replugged; 2s watcher restores RX to Running within <= 3.0s.
    mock.reconnect_device("wasapi-headphones-default");
    let recovered = poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().inbound_rx.status == PipelineStatus::Running
    });
    assert!(
        recovered,
        "RX must auto-recover to Running within 3s of replug"
    );

    let stereo_in: Vec<f32> = sine_mono(480 * 20, 500.0)
        .iter()
        .flat_map(|&s| [s, s])
        .collect();
    mock.pump_synthetic_input("wasapi-cable-b-capture", &stereo_in);
    let mut rx_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-headphones-default", b),
        &mut rx_buf,
        Duration::from_secs(3)
    ));

    // Step 3a: tray "Bypass Noise Cancellation" toggles both pipelines, audio keeps flowing.
    handle.set_bypass(true).expect("tray bypass on");
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Bypassed);
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Bypassed);
    handle.set_bypass(false).expect("tray bypass off");
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Running);
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Running);

    // Step 3b: tray "Quit noiseX" === clean engine stop: all stopped, config flushed.
    handle.stop_engine().expect("quit");
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Stopped);
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Stopped);
    assert!(cfg_path.exists(), "config.toml must be flushed on quit");
    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(saved.contains("bidirectional"), "saved mode: {saved}");
}

/// FLOW-004 edge: a manual Quit/Stop while RX is degraded cancels the reconnect
/// watcher permanently — a later replug must not resurrect the pipeline (US-007 Edge).
#[test]
fn test_flow004_quit_while_degraded_cancels_reconnect() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::dual_cable_setup());
    let endpoints = mock.list_endpoints(None).expect("list");
    let handle = EngineController::spawn(Box::new((*mock).clone()), dir.path().join("config.toml"));
    handle
        .set_pipeline_endpoints(
            PipelineId::OutboundTx,
            pair(&endpoints, "wasapi-mic-default", "wasapi-cable-a-render"),
        )
        .expect("tx endpoints");
    handle
        .set_pipeline_endpoints(
            PipelineId::InboundRx,
            pair(
                &endpoints,
                "wasapi-cable-b-capture",
                "wasapi-headphones-default",
            ),
        )
        .expect("rx endpoints");
    handle
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect("bidirectional");
    handle.start_engine().expect("start");
    handle.notify_ui_visibility(false);

    mock.trigger_device_disconnect("wasapi-headphones-default");
    assert!(poll_until(Duration::from_secs(3), || {
        handle.read_telemetry_snapshot().inbound_rx.status == PipelineStatus::DegradedDeviceLost
    }));

    // Quit while degraded, then replug: RX must stay Stopped.
    handle.stop_engine().expect("quit while degraded");
    mock.reconnect_device("wasapi-headphones-default");
    std::thread::sleep(Duration::from_millis(400));
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Stopped);
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Stopped);
}
