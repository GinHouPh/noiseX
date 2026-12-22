use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{
    AudioBackend, AudioEndpointInfo, AudioHostKind, EndpointDirection, MockAudioBackend,
};
use noisex_core::{
    EndpointRef, EngineController, PipelineEndpointConfig, PipelineId, PipelineMode,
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
fn test_flow003_asio_hybrid_input_to_wasapi_cable_and_dual_stereo_panning_preserved() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = Arc::new(MockAudioBackend::asio_hybrid_setup());
    let endpoints = mock.list_endpoints(None).expect("list");
    let handle = EngineController::spawn(Box::new((*mock).clone()), dir.path().join("config.toml"));

    // TX: ASIO XLR input -> WASAPI VB-Cable A output (hybrid single-ASIO-driver allowed, DR-003)
    handle
        .set_pipeline_endpoints(
            PipelineId::OutboundTx,
            pair(&endpoints, "asio-focusrite-usb", "wasapi-cable-a-render"),
        )
        .expect("tx asio hybrid");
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

    // RX DualStereo via advanced DSP config
    let mut dsp = handle.current_config().dsp;
    dsp.profile = noisex_dsp::DenoiserProfile::Eco;
    handle
        .set_advanced_dsp(dsp, RxChannelMode::DualStereo)
        .expect("dual stereo mode");

    handle
        .set_pipeline_mode(PipelineMode::Bidirectional)
        .expect("bidirectional hybrid");
    handle
        .start_engine()
        .expect("asio hybrid bidirectional starts");

    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Running);
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Running);

    // ASIO input -> WASAPI cable output carries processed audio
    mock.pump_synthetic_input("asio-focusrite-usb", &sine_mono(480 * 20, 300.0));
    let mut tx_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx_buf,
        Duration::from_secs(3)
    ));

    // DualStereo panning: speech ONLY on Left must stay panned Left on headphones.
    // Feed continuously (realtime-paced) while collecting rendered stereo.
    let mut collected: Vec<f32> = Vec::new();
    let mut chunk = vec![0.0_f32; 480 * 2];
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_millis(600) {
        let mut stereo_in = Vec::with_capacity(480 * 2);
        for s in sine_mono(480, 500.0) {
            stereo_in.push(s);
            stereo_in.push(0.0);
        }
        mock.pump_synthetic_input("wasapi-cable-b-capture", &stereo_in);
        mock.pull_synthetic_output("wasapi-headphones-default", &mut chunk);
        collected.extend_from_slice(&chunk);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!collected.is_empty());
    // Measure after the first 250 ms (pipeline latency + prefill settle).
    let tail_start = (collected.len() / 60) * 25;
    let tail = &collected[tail_start..];
    let left_rms = channel_rms(tail, 2, 0);
    let right_rms = channel_rms(tail, 2, 1);
    assert!(
        left_rms > 1.0e-3,
        "DualStereo left channel must carry speech: {left_rms}"
    );
    assert!(
        left_rms > 10.0 * right_rms.max(1.0e-9),
        "DualStereo panning not preserved: L={left_rms:.5} R={right_rms:.5} (need >20 dB separation)"
    );

    handle.stop_engine().expect("stop");
}

#[test]
fn test_flow003_dual_stereo_downmixes_safely_to_mono_output_device() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Custom mock setup: RX output is a MONO headphone device while DualStereo is selected.
    let endpoints = vec![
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
            "wasapi-cable-b-capture",
            "CABLE-B Output (VB-Audio Cable B)",
            AudioHostKind::Wasapi,
            EndpointDirection::Input,
            48_000,
            2,
            false,
        ),
        MockAudioBackend::make_endpoint(
            "wasapi-mono-headphones",
            "Mono Headset (USB)",
            AudioHostKind::Wasapi,
            EndpointDirection::Output,
            48_000,
            1,
            true,
        ),
        MockAudioBackend::make_endpoint(
            "wasapi-cable-a-render",
            "CABLE-A Input (VB-Audio Cable A)",
            AudioHostKind::Wasapi,
            EndpointDirection::Output,
            48_000,
            2,
            false,
        ),
        MockAudioBackend::make_endpoint(
            "wasapi-cable-a-capture",
            "CABLE-A Output (VB-Audio Cable A)",
            AudioHostKind::Wasapi,
            EndpointDirection::Input,
            48_000,
            2,
            false,
        ),
    ];
    let mock = Arc::new(MockAudioBackend::with_endpoints(endpoints.clone(), false));
    let handle = EngineController::spawn(Box::new((*mock).clone()), dir.path().join("config.toml"));

    handle
        .set_pipeline_endpoints(
            PipelineId::InboundRx,
            pair(
                &endpoints,
                "wasapi-cable-b-capture",
                "wasapi-mono-headphones",
            ),
        )
        .expect("rx mono output endpoints");
    let dsp = handle.current_config().dsp;
    handle
        .set_advanced_dsp(dsp, RxChannelMode::DualStereo)
        .expect("dual stereo with mono output");
    handle
        .set_pipeline_mode(PipelineMode::InboundOnly)
        .expect("inbound only");
    handle
        .start_engine()
        .expect("dual stereo -> mono output starts without panic");

    let stereo_in: Vec<f32> = sine_mono(480 * 20, 500.0)
        .iter()
        .flat_map(|&s| [s, s])
        .collect();
    mock.pump_synthetic_input("wasapi-cable-b-capture", &stereo_in);
    let mut buf = vec![0.0_f32; 480];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-mono-headphones", b),
        &mut buf,
        Duration::from_secs(3)
    ));
    assert!(buf.iter().all(|s| s.is_finite()));

    handle.stop_engine().expect("stop");
}
