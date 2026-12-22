use std::path::PathBuf;
use std::process::Command;

use hound::WavReader;
use noisex_audio::AudioEndpointInfo;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProcessJsonContract {
    input_rms_dbfs: f32,
    output_rms_dbfs: f32,
    noise_floor_reduction_db: f32,
    peak_dbfs: f32,
    rtf: f32,
    frames_processed: u64,
}

fn cli_exe() -> &'static str {
    env!("CARGO_BIN_EXE_noisex-cli")
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("fixtures")
}

#[test]
fn test_flow005_devices_table_and_json_contract() {
    let temp = tempfile::tempdir().expect("tempdir");

    // Human-readable table with (Virtual Cable) marker
    let table_out = Command::new(cli_exe())
        .env("NOISEX_USE_MOCK_AUDIO", "1")
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args(["devices"])
        .output()
        .expect("run noisex-cli devices");
    assert_eq!(table_out.status.code(), Some(0));
    let stdout_str = String::from_utf8_lossy(&table_out.stdout);
    assert!(
        stdout_str.contains("(Virtual Cable)"),
        "CLI stdout must include (Virtual Cable) marker: {stdout_str}"
    );

    // Strict JSON array contract
    let json_out = Command::new(cli_exe())
        .env("NOISEX_USE_MOCK_AUDIO", "1")
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args(["devices", "--json"])
        .output()
        .expect("run noisex-cli devices --json");
    assert_eq!(json_out.status.code(), Some(0));
    let parsed: Vec<AudioEndpointInfo> =
        serde_json::from_slice(&json_out.stdout).expect("valid AudioEndpointInfo JSON array");
    assert_eq!(parsed.len(), 4);
    assert!(parsed.iter().any(|e| e.is_virtual_cable));

    // Negative: unavailable ASIO on mock setup exits with code 2
    let asio_out = Command::new(cli_exe())
        .env("NOISEX_USE_MOCK_AUDIO", "1")
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args(["devices", "--host", "asio"])
        .output()
        .expect("run noisex-cli devices --host asio");
    assert_eq!(asio_out.status.code(), Some(2));
}

#[test]
fn test_flow005_process_eco_max_44k1_empty_and_negative_errors() {
    let temp = tempfile::tempdir().expect("tempdir");
    let fix = fixtures_dir();
    let in_48k = fix.join("noisy_speech_48k_mono.wav");
    let in_44k = fix.join("noisy_speech_44k1_stereo.wav");
    let in_empty = fix.join("empty_0frames.wav");

    for profile in ["eco", "max"] {
        let out_wav = temp.path().join(format!("clean_{profile}.wav"));
        let res = Command::new(cli_exe())
            .env("NOISEX_LOG_DIR", temp.path().join("logs"))
            .args([
                "process",
                "--input",
                in_48k.to_str().expect("utf8"),
                "--output",
                out_wav.to_str().expect("utf8"),
                "--profile",
                profile,
                "--strength",
                "1.0",
                "--gate-dbfs",
                "-45.0",
                "--json",
            ])
            .output()
            .expect("run noisex-cli process");
        assert_eq!(
            res.status.code(),
            Some(0),
            "process failed for {profile}: {}",
            String::from_utf8_lossy(&res.stderr)
        );

        let report: ProcessJsonContract =
            serde_json::from_slice(&res.stdout).expect("strict ProcessJsonContract");
        assert_eq!(report.frames_processed, 120_000);
        assert!(
            report.noise_floor_reduction_db >= 18.0,
            "NFR-003 violated on {profile}: expected >= 18.0 dB, got {:.2} dB",
            report.noise_floor_reduction_db
        );
        assert!(report.peak_dbfs <= -0.099);
        assert!(report.rtf.is_finite() && report.rtf >= 0.0);
        assert!(report.input_rms_dbfs.is_finite() && report.output_rms_dbfs.is_finite());

        // Verify output WAV samples contain 0 NaNs and stay <= -0.1 dBFS
        let mut reader = WavReader::open(&out_wav).expect("open output wav");
        for sample in reader.samples::<f32>() {
            let s = sample.expect("read f32 sample");
            assert!(s.is_finite() && s.abs() <= 0.9886);
        }
    }

    // 44.1 kHz DualStereo WAV processing
    let out_44k = temp.path().join("clean_44k1_stereo.wav");
    let res_44k = Command::new(cli_exe())
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args([
            "process",
            "-i",
            in_44k.to_str().expect("utf8"),
            "-o",
            out_44k.to_str().expect("utf8"),
            "--profile",
            "max",
            "--rx-mode",
            "dual_stereo",
            "--json",
        ])
        .output()
        .expect("run 44.1k stereo process");
    assert_eq!(res_44k.status.code(), Some(0));

    // Edge: 0-frame empty WAV
    let out_empty = temp.path().join("clean_empty.wav");
    let res_empty = Command::new(cli_exe())
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args([
            "process",
            "-i",
            in_empty.to_str().expect("utf8"),
            "-o",
            out_empty.to_str().expect("utf8"),
            "--json",
        ])
        .output()
        .expect("run 0-frame process");
    assert_eq!(res_empty.status.code(), Some(0));
    let empty_rep: ProcessJsonContract =
        serde_json::from_slice(&res_empty.stdout).expect("empty report JSON");
    assert_eq!(empty_rep.frames_processed, 0);

    // Negative 1: missing input file -> exit 2
    let missing_res = Command::new(cli_exe())
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args([
            "process",
            "-i",
            temp.path().join("missing.wav").to_str().expect("utf8"),
            "-o",
            temp.path().join("out.wav").to_str().expect("utf8"),
        ])
        .output()
        .expect("run missing input");
    assert_eq!(missing_res.status.code(), Some(2));

    // Negative 2: corrupt WAV file -> exit 2
    let corrupt_path = temp.path().join("bad.wav");
    std::fs::write(&corrupt_path, b"CORRUPT_HEADER_DATA").expect("write corrupt");
    let corrupt_res = Command::new(cli_exe())
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args([
            "process",
            "-i",
            corrupt_path.to_str().expect("utf8"),
            "-o",
            temp.path().join("out2.wav").to_str().expect("utf8"),
        ])
        .output()
        .expect("run corrupt wav");
    assert_eq!(corrupt_res.status.code(), Some(2));

    // Negative 3: --input == --output -> exit 2
    let collide_res = Command::new(cli_exe())
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args([
            "process",
            "-i",
            in_48k.to_str().expect("utf8"),
            "-o",
            in_48k.to_str().expect("utf8"),
        ])
        .output()
        .expect("run colliding paths");
    assert_eq!(collide_res.status.code(), Some(2));
}
