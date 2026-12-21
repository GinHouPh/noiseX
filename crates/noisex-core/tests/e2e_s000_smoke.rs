use std::fs;

use noisex_audio::MockAudioBackend;
use noisex_core::{
    load_config, EngineController, EngineErrorCode, PipelineStatus, RoutingValidation,
};
use noisex_dsp::DenoiserProfile;

#[test]
fn e2e_s000_roundtrip_config_engine_and_mock_devices() {
    let temp = tempfile::tempdir().expect("tempdir");
    let cfg_path = temp.path().join("config.toml");

    // 1. Missing-file first-run bootstrap (WF-004): auto-seeds physical mic + virtual cable + headphones.
    assert!(!cfg_path.exists());
    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        cfg_path.clone(),
    );
    assert!(
        cfg_path.exists(),
        "First-run EngineController::spawn must persist seeded config.toml"
    );

    let endpoints = handle.list_endpoints();
    assert_eq!(endpoints.len(), 4);
    assert!(endpoints
        .iter()
        .any(|e| e.is_virtual_cable
            && e.virtual_cable_group_key.as_deref() == Some("vb-cable-default")));

    let seeded_cfg = handle.current_config();
    assert!(seeded_cfg.outbound_tx.input_device.is_some());
    assert!(seeded_cfg.outbound_tx.output_device.is_some());
    assert_eq!(
        handle.read_telemetry_snapshot().routing_validation,
        RoutingValidation::Valid
    );

    // 2. Engine lifecycle + DSP mutation + atomic persistence round-trip.
    handle
        .start_engine()
        .expect("OutboundOnly topology is valid");
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Running
    );

    handle.set_denoiser_profile(DenoiserProfile::Max);
    handle.set_suppression_strength(0.95);
    handle
        .set_bypass(true)
        .expect("toggle bypass while running");
    assert_eq!(
        handle.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Bypassed
    );
    handle.stop_engine().expect("stop engine");

    // 3. Reload persisted config.toml from disk and confirm mutations survived.
    let (reloaded, load_err) = load_config(&cfg_path);
    assert!(load_err.is_none());
    assert_eq!(reloaded.dsp.profile, DenoiserProfile::Max);
    assert!((reloaded.dsp.suppression_strength - 0.95).abs() < 1e-6);
}

#[test]
fn e2e_s000_corrupt_config_creates_backup_and_restores_defaults() {
    let temp = tempfile::tempdir().expect("tempdir");
    let cfg_path = temp.path().join("config.toml");
    fs::write(&cfg_path, b"{{{invalid_toml_bytes").expect("write corrupt config");

    let (recovered, err) = load_config(&cfg_path);
    let err = err.expect("must return ErrConfigCorrupt warning");
    assert_eq!(err.code, EngineErrorCode::ErrConfigCorrupt);
    assert_eq!(recovered.dsp.profile, DenoiserProfile::Eco);
    assert!(
        cfg_path.with_extension("toml.bak").exists(),
        "corrupt config must be backed up to config.toml.bak (NFR-009)"
    );
}
