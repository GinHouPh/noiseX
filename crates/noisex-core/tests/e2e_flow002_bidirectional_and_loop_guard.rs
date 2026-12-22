use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{
    AudioBackend, AudioEndpointInfo, AudioHostKind, EndpointDirection, MockAudioBackend,
};
use noisex_core::{
    AppConfig, EndpointRef, EngineController, PipelineEndpointConfig, PipelineId, PipelineMode,
    PipelineStatus, RxChannelMode,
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

fn channel_rms(interleaved: &[f32], channels: usize, channel: usize) -> f32 {
    let mut sum_sq = 0.0_f64;
    let mut count = 0_u64;
    for frame in interleaved.chunks_exact(channels) {
        let v = frame[channel] as f64;
        sum_sq += v * v;
        count += 1;
    }
    if count == 0 {
        0.0
    } else {
        (sum_sq / (count as f64)).sqrt() as f32
    }
}

#[test]
fn test_flow002_single_cable_bidirectional_blocked_then_dual_cable_streams_both_ways() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::default_desktop_setup());
    let endpoints = mock.list_endpoints(None).expect("list");
    let handle = EngineController::spawn(Box::new((*mock).clone()), dir.path().join("config.toml"));

    // Configure Bidirectional on the SINGLE default VB-Cable pair.
    handle
        .set_pipeline_endpoints(
            PipelineId::InboundRx,
            pair(
                &endpoints,
                "wasapi-cable-a-capture",
                "wasapi-headphones-default",
            ),
        )
        .expect("set rx endpoints");
    handle
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect("mode switch while stopped only stages config");

    // Start must be blocked by DR-001 Feedback Loop Guard.
    let start_err = handle
        .start_engine()
        .expect_err("single-cable bidirectional start must be rejected");
    assert_eq!(
        start_err.code.as_wire_str(),
        "ERR_SINGLE_CABLE_BIDIRECTIONAL"
    );
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Stopped);

    // Switch back to OutboundOnly (single cable is valid for TX alone) and start it.
    handle
        .set_pipeline_mode(PipelineMode::OutboundOnly)
        .expect("outbound only");
    handle
        .start_engine()
        .expect("outbound only starts on single cable");
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Running
    );

    // Hot-switch attempt to Bidirectional on the same cable must be rejected
    // while the running OutboundOnly pipeline keeps streaming (US-006 Edge).
    let switch_err = handle
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect_err("hot-switch to single-cable bidirectional must be rejected");
    assert_eq!(
        switch_err.code.as_wire_str(),
        "ERR_SINGLE_CABLE_BIDIRECTIONAL"
    );
    assert_eq!(
        handle.current_config().pipeline_mode,
        PipelineMode::OutboundOnly,
        "rejected hot-switch must keep previous valid mode"
    );
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Running
    );

    // TX still delivers processed audio after the rejected switch.
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut tx_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx_buf,
        Duration::from_secs(3)
    ));
    handle.stop_engine().expect("stop");

    // Dual-cable setup: Bidirectional must validate and stream both directions.
    let dir2 = tempfile::tempdir().expect("tempdir2");
    let mock2 = Arc::new(MockAudioBackend::dual_cable_setup());
    let eps2 = mock2.list_endpoints(None).expect("list2");
    let handle2 =
        EngineController::spawn(Box::new((*mock2).clone()), dir2.path().join("config.toml"));
    handle2
        .set_pipeline_endpoints(
            PipelineId::OutboundTx,
            pair(&eps2, "wasapi-mic-default", "wasapi-cable-a-render"),
        )
        .expect("tx dual");
    handle2
        .set_pipeline_endpoints(
            PipelineId::InboundRx,
            pair(&eps2, "wasapi-cable-b-capture", "wasapi-headphones-default"),
        )
        .expect("rx dual");
    handle2
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect("bidirectional dual cables");
    handle2
        .start_engine()
        .expect("dual-cable bidirectional starts");

    mock2.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut tx2 = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock2.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx2,
        Duration::from_secs(3)
    ));

    let stereo_in: Vec<f32> = sine_mono(480 * 20, 500.0)
        .iter()
        .flat_map(|&s| [s, s])
        .collect();
    mock2.pump_synthetic_input("wasapi-cable-b-capture", &stereo_in);
    let mut rx2 = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock2.pull_synthetic_output("wasapi-headphones-default", b),
        &mut rx2,
        Duration::from_secs(3)
    ));

    handle2.stop_engine().expect("stop dual");
    let _ = AppConfig::default();
}
