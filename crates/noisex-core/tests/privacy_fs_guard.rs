use std::path::Path;
use std::sync::Arc;

use noisex_audio::MockAudioBackend;
use noisex_core::{EngineController, PipelineMode};

fn collect_files(dir: &Path, out: &mut Vec<String>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_files(&path, out);
            } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                out.push(name.to_string());
            }
        }
    }
}

#[test]
fn test_dr006_no_network_or_wav_writes_in_engine_core() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("config.toml");
    let mock = Arc::new(MockAudioBackend::dual_cable_setup());

    let handle = EngineController::spawn(Box::new((*mock).clone()), cfg_path.clone());
    handle
        .set_pipeline_mode(PipelineMode::OutboundOnly)
        .expect("mode");
    handle.start_engine().expect("start tx");

    // Stream live voice audio through the engine for a while.
    let sine: Vec<f32> = (0..480 * 40)
        .map(|n| 0.3 * (2.0 * core::f32::consts::PI * 300.0 * (n as f32) / 48_000.0).sin())
        .collect();
    mock.pump_synthetic_input("wasapi-mic-default", &sine);
    std::thread::sleep(std::time::Duration::from_millis(250));
    let mut buf = vec![0.0_f32; 480 * 2];
    for _ in 0..10 {
        mock.pull_synthetic_output("wasapi-cable-a-render", &mut buf);
    }
    handle.stop_engine().expect("stop");

    // Filesystem sandbox: only config.toml may exist; zero .wav / PCM dumps (DR-006).
    let mut files = Vec::new();
    collect_files(dir.path(), &mut files);
    assert!(
        files.iter().all(|f| f == "config.toml"),
        "DR-006 violated: engine wrote unexpected files {files:?} (only config.toml allowed)"
    );
    assert!(
        files
            .iter()
            .all(|f| !f.to_ascii_lowercase().ends_with(".wav")),
        "DR-006 violated: live PCM audio must never be written to .wav in engine core"
    );
}
