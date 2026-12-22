use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{AudioBackend, AudioEndpointInfo, MockAudioBackend};
use noisex_core::{
    load_config, save_config, AppConfig, EndpointRef, EngineController, PipelineEndpointConfig,
    PipelineId, PipelineMode, PipelineStatus,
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

fn collect_tx(mock: &MockAudioBackend, window: Duration) -> Vec<f32> {
    let mut collected = Vec::new();
    let mut chunk = vec![0.0_f32; 480 * 2];
    let t0 = Instant::now();
    while t0.elapsed() < window {
        mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480, 300.0));
        mock.pull_synthetic_output("wasapi-cable-a-render", &mut chunk);
        collected.extend_from_slice(&chunk);
        std::thread::sleep(Duration::from_millis(10));
    }
    collected
}

/// FLOW-006: hotkey-equivalent engine actions (Bypass + TX Mute) keep RX flowing,
/// and a persisted minimized-login configuration restores mode/bindings on respawn.
#[test]
fn test_flow006_hotkey_mute_bypass_and_minimized_login_resume() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("config.toml");
    let mut cfg = AppConfig {
        auto_start_pipelines: true,
        launch_at_login: true,
        hotkey_bypass: "Ctrl+Alt+F9".to_string(),
        hotkey_tx_mute: "Ctrl+Alt+F10".to_string(),
        pipeline_mode: PipelineMode::Bidirectional,
        ..Default::default()
    };
    cfg.seed_first_run_endpoints(
        &MockAudioBackend::dual_cable_setup()
            .list_endpoints(None)
            .expect("list"),
    );
    save_config(&cfg_path, &cfg).expect("seed persisted minimized-login config");

    let mock = Arc::new(MockAudioBackend::dual_cable_setup());
    let endpoints = mock.list_endpoints(None).expect("list");
    let handle = EngineController::spawn(Box::new((*mock).clone()), cfg_path.clone());
    let current = handle.current_config();
    assert!(current.launch_at_login);
    assert!(current.auto_start_pipelines);
    assert_eq!(current.pipeline_mode, PipelineMode::Bidirectional);
    assert_eq!(current.hotkey_bypass, "Ctrl+Alt+F9");
    assert_eq!(current.hotkey_tx_mute, "Ctrl+Alt+F10");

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

    // Minimized-login resume at engine level: persisted mode starts without UI.
    handle.start_engine().expect("auto-start bidirectional");
    let snap = handle.read_telemetry_snapshot();
    assert_eq!(snap.outbound_tx.status, PipelineStatus::Running);
    assert_eq!(snap.inbound_rx.status, PipelineStatus::Running);

    // Hotkey-equivalent actions: Bypass on, then TX Mute.
    handle.set_bypass(true).expect("hotkey bypass on");
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Bypassed
    );
    handle.set_tx_mute(true).expect("hotkey tx mute on");

    // Drain in-flight audio, then TX must be silent even while bypassed (DR-010).
    let _drained = collect_tx(&mock, Duration::from_millis(600));
    let collected = collect_tx(&mock, Duration::from_millis(400));
    let tail_start = (collected.len() / 40) * 8;
    let tail = &collected[tail_start..];
    let peak = tail.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    assert!(
        peak < 1.0e-4,
        "FLOW-006: muted+bypassed TX must be silent, peak={peak}"
    );

    // RX callers' audio still flows while TX is muted+bypassed.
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

    handle.set_tx_mute(false).expect("hotkey tx mute off");
    handle.set_bypass(false).expect("hotkey bypass off");
    handle.stop_engine().expect("stop");

    // Persisted login/hotkey preferences survive a stop + respawn cycle.
    let (loaded, err) = load_config(&cfg_path);
    assert!(err.is_none());
    assert!(loaded.launch_at_login);
    assert_eq!(loaded.hotkey_bypass, "Ctrl+Alt+F9");
    assert_eq!(loaded.hotkey_tx_mute, "Ctrl+Alt+F10");
    assert_eq!(loaded.pipeline_mode, PipelineMode::Bidirectional);

    let handle2 = EngineController::spawn(Box::new((*mock).clone()), cfg_path.clone());
    let resumed = handle2.current_config();
    assert_eq!(resumed.pipeline_mode, PipelineMode::Bidirectional);
    assert_eq!(resumed.hotkey_bypass, "Ctrl+Alt+F9");
    assert_eq!(resumed.hotkey_tx_mute, "Ctrl+Alt+F10");
    handle2.stop_engine().expect("stop2");
}

#[test]
fn test_flow006_duplicate_and_invalid_hotkey_bindings_sanitize_deterministically() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("config.toml");
    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        cfg_path.clone(),
    );

    // Invalid chord → field default; duplicate chord → TX Mute unbound.
    handle
        .set_startup_preferences(true, "Ctrl++B", "Ctrl+Alt+M")
        .expect("persist invalid bypass");
    let cfg = handle.current_config();
    assert!(cfg.launch_at_login);
    assert_eq!(cfg.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(cfg.hotkey_tx_mute, "Ctrl+Alt+M");

    handle
        .set_startup_preferences(false, "ctrl+alt+b", "CTRL+ALT+B")
        .expect("persist duplicate");
    let cfg = handle.current_config();
    assert!(!cfg.launch_at_login);
    assert_eq!(cfg.hotkey_bypass, "ctrl+alt+b");
    assert_eq!(cfg.hotkey_tx_mute, "");

    // Oversize garbage → defaults; explicit empty stays unbound.
    let garbage = "Nope+".to_string() + &"Z".repeat(80);
    handle
        .set_startup_preferences(true, &garbage, "")
        .expect("persist oversize");
    let cfg = handle.current_config();
    assert_eq!(cfg.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(cfg.hotkey_tx_mute, "");

    // Sanitized values are what actually lands on disk.
    let (loaded, err) = load_config(&cfg_path);
    assert!(err.is_none());
    assert_eq!(loaded.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(loaded.hotkey_tx_mute, "");
    assert!(loaded.launch_at_login);
}
