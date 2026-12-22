use noisex_core::{load_config, save_config, AppConfig, EngineErrorCode};

#[test]
fn test_atomic_save_leaves_no_tmp_file_and_roundtrips() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let tmp_path = path.with_extension("toml.tmp");

    let mut cfg = AppConfig::default();
    cfg.dsp.suppression_strength = 0.42;
    save_config(&path, &cfg).expect("atomic save");

    assert!(path.exists());
    assert!(
        !tmp_path.exists(),
        "atomic write-temp + rename must not leave config.toml.tmp behind"
    );

    let (loaded, err) = load_config(&path);
    assert!(err.is_none());
    assert!((loaded.dsp.suppression_strength - 0.42).abs() < 1e-6);
}

#[test]
fn test_load_config_oversize_file_is_backed_up_and_defaults_restored() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let oversize = "x".repeat(70_000);
    std::fs::write(&path, oversize).expect("write oversize");

    let (recovered, err) = load_config(&path);
    let err = err.expect("oversize must produce ErrConfigCorrupt");
    assert_eq!(err.code, EngineErrorCode::ErrConfigCorrupt);
    assert_eq!(recovered.schema_version, 1);
    assert!(path.with_extension("toml.bak").exists());
}

#[test]
fn test_load_config_sanitizes_nan_and_out_of_range_dsp_values() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        r#"
schema_version = 1
pipeline_mode = "outbound_only"
auto_start_pipelines = false
start_minimized_to_tray = false
rx_channel_mode = "mono_centered"
ui_advanced_open = false

[outbound_tx]
preferred_buffer_frames = 99999

[inbound_rx]
preferred_buffer_frames = 10

[dsp]
profile = "eco"
suppression_strength = nan
hpf_enabled = true
hpf_cutoff_hz = 5.0
vad_gate_enabled = true
vad_gate_threshold_dbfs = 12.0
limiter_ceiling_dbfs = 3.0
"#,
    )
    .expect("write raw toml");

    let (cfg, err) = load_config(&path);
    assert!(
        err.is_none(),
        "out-of-range values clamp in place, not corruption: {err:?}"
    );
    assert!(
        (cfg.dsp.suppression_strength - 0.85).abs() < 1e-6,
        "NaN strength must fall back to 0.85 (DR-007)"
    );
    assert!((cfg.dsp.hpf_cutoff_hz - 60.0).abs() < 1e-6);
    assert!((cfg.dsp.vad_gate_threshold_dbfs - (-20.0)).abs() < 1e-6);
    assert!((cfg.dsp.limiter_ceiling_dbfs - (-0.1)).abs() < 1e-6);
    assert_eq!(cfg.outbound_tx.preferred_buffer_frames, Some(2048));
    assert_eq!(cfg.inbound_rx.preferred_buffer_frames, Some(64));
}
