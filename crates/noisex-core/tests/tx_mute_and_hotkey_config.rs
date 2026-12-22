use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_audio::{AudioBackend, AudioEndpointInfo, MockAudioBackend};
use noisex_core::{
    load_config, save_config, AppConfig, EndpointRef, EngineController, PipelineEndpointConfig,
    PipelineId, PipelineMode,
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

/// Realtime-paced TX collect: pumps mic sine every 10 ms, returns rendered cable samples.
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

#[test]
fn test_dr010_tx_mute_silences_tx_output_rx_unaffected() {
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
    handle.start_engine().expect("start bidirectional");

    // Baseline: unmuted TX delivers processed audio to CABLE-A.
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    let mut tx_buf = vec![0.0_f32; 480 * 2];
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx_buf,
        Duration::from_secs(3)
    ));

    // DR-010: mute silences TX output. Drain pre-mute in-flight audio first
    // (rings + delay lines), then measure a fresh settled window.
    handle.set_tx_mute(true).expect("mute TX");
    let _drained = collect_tx(&mock, Duration::from_millis(700));
    let collected = collect_tx(&mock, Duration::from_millis(500));
    assert!(!collected.is_empty());
    let tail_start = (collected.len() / 50) * 10; // discard first ~100 ms
    let tail = &collected[tail_start..];
    let peak = tail.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    assert!(
        peak < 1.0e-4,
        "DR-010 violated: muted TX output must be silence, peak={peak}"
    );

    // RX is unaffected while TX is muted.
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

    // Mute overrides bypassed dry audio too, and unmute restores flow.
    handle.set_bypass(true).expect("bypass on");
    let _drained = collect_tx(&mock, Duration::from_millis(500));
    let collected = collect_tx(&mock, Duration::from_millis(400));
    let tail_start = (collected.len() / 40) * 8;
    let tail = &collected[tail_start..];
    let peak = tail.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    assert!(
        peak < 1.0e-4,
        "DR-010 violated: mute must override bypassed dry TX, peak={peak}"
    );
    handle.set_bypass(false).expect("bypass off");
    handle.set_tx_mute(false).expect("unmute TX");
    mock.pump_synthetic_input("wasapi-mic-default", &sine_mono(480 * 20, 300.0));
    assert!(poll_pull_until_nonzero(
        |b| mock.pull_synthetic_output("wasapi-cable-a-render", b),
        &mut tx_buf,
        Duration::from_secs(3)
    ));

    handle.stop_engine().expect("stop");
}

#[test]
fn test_hotkey_config_defaults_sanitize_and_duplicate_chord_unbinds_mute() {
    // Defaults (CR-004): launch_at_login off, Ctrl+Alt+B / Ctrl+Alt+M.
    let cfg = AppConfig::default();
    assert!(!cfg.launch_at_login);
    assert_eq!(cfg.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(cfg.hotkey_tx_mute, "Ctrl+Alt+M");

    // Unparseable and oversize bindings fall back to defaults; whitespace is trimmed.
    let mut cfg = AppConfig {
        hotkey_bypass: "Ctrl++B".to_string(),
        hotkey_tx_mute: format!("  {}  ", "Ctrl+Alt+".to_string() + &"X".repeat(80)),
        ..Default::default()
    };
    cfg.sanitize_in_place();
    assert_eq!(cfg.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(cfg.hotkey_tx_mute, "Ctrl+Alt+M");

    let mut cfg = AppConfig {
        hotkey_bypass: "  ctrl+alt+F9 ".to_string(),
        hotkey_tx_mute: "shift+F4".to_string(),
        ..Default::default()
    };
    cfg.sanitize_in_place();
    assert_eq!(cfg.hotkey_bypass, "ctrl+alt+F9");
    assert_eq!(cfg.hotkey_tx_mute, "shift+F4");

    // Duplicate chord (case-insensitive) clears TX Mute to unbound.
    let mut cfg = AppConfig {
        hotkey_bypass: "Ctrl+Alt+B".to_string(),
        hotkey_tx_mute: "ctrl+alt+b".to_string(),
        ..Default::default()
    };
    cfg.sanitize_in_place();
    assert_eq!(cfg.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(cfg.hotkey_tx_mute, "");

    // Empty binding stays unbound (UI "clear to unbound" semantics).
    let mut cfg = AppConfig {
        hotkey_tx_mute: String::new(),
        ..Default::default()
    };
    cfg.sanitize_in_place();
    assert_eq!(cfg.hotkey_tx_mute, "");

    // Round-trip persists all three new fields.
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let cfg = AppConfig {
        launch_at_login: true,
        hotkey_bypass: "Ctrl+Alt+F9".to_string(),
        ..Default::default()
    };
    save_config(&path, &cfg).expect("save");
    let (loaded, err) = load_config(&path);
    assert!(err.is_none());
    assert!(loaded.launch_at_login);
    assert_eq!(loaded.hotkey_bypass, "Ctrl+Alt+F9");

    // Legacy TOML without the new keys loads with defaults (serde(default)).
    let legacy = dir.path().join("legacy.toml");
    std::fs::write(
        &legacy,
        "schema_version = 1\npipeline_mode = \"outbound_only\"\n",
    )
    .expect("write legacy");
    let (loaded, err) = load_config(&legacy);
    assert!(err.is_none(), "legacy config must load: {err:?}");
    assert!(!loaded.launch_at_login);
    assert_eq!(loaded.hotkey_bypass, "Ctrl+Alt+B");
    assert_eq!(loaded.hotkey_tx_mute, "Ctrl+Alt+M");
}

#[test]
fn test_tx_mute_requires_live_tx_pipeline() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mock = MockAudioBackend::default_desktop_setup();
    let handle = EngineController::spawn(Box::new(mock), dir.path().join("config.toml"));

    let err = handle
        .set_tx_mute(true)
        .expect_err("mute while stopped must fail");
    assert_eq!(err.code.as_wire_str(), "ERR_PIPELINE_NOT_RUNNING");

    handle.start_engine().expect("start outbound");
    handle.set_tx_mute(true).expect("mute while running");
    handle.set_tx_mute(false).expect("unmute while running");
    handle.stop_engine().expect("stop");

    let err = handle
        .set_tx_mute(true)
        .expect_err("mute after stop must fail");
    assert_eq!(err.code.as_wire_str(), "ERR_PIPELINE_NOT_RUNNING");
}
