use std::process::Command;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BenchJsonContract {
    profile: String,
    channels: usize,
    rtf: f32,
    target_rtf: f32,
    estimated_latency_ms: f32,
    target_latency_ms: f32,
    zero_nans: bool,
    passed: bool,
}

fn cli_exe() -> &'static str {
    env!("CARGO_BIN_EXE_noisex-cli")
}

#[test]
fn test_nfr001_and_nfr004_bench_rtf_and_latency_budgets() {
    let temp = tempfile::tempdir().expect("tempdir");

    let mut cmd = Command::new(cli_exe());
    cmd.env("NOISEX_LOG_DIR", temp.path().join("logs")).args([
        "bench",
        "--profile",
        "both",
        "--channels",
        "1",
        "--duration-secs",
        "10",
        "--json",
    ]);
    // Only enforce strict `--assert-budgets` RTF wall-clock gate in optimized `--release` runs (`NFR-004`).
    if !cfg!(debug_assertions) {
        cmd.arg("--assert-budgets");
    }

    let out = cmd.output().expect("run noisex-cli bench");
    assert_eq!(
        out.status.code(),
        Some(0),
        "bench failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let reports: Vec<BenchJsonContract> =
        serde_json::from_slice(&out.stdout).expect("strict BenchJsonContract array");
    assert_eq!(reports.len(), 2);

    let eco = reports
        .iter()
        .find(|r| r.profile == "eco")
        .expect("eco row");
    let max = reports
        .iter()
        .find(|r| r.profile == "max")
        .expect("max row");

    assert!(eco.zero_nans && max.zero_nans);
    assert_eq!(eco.channels, 1);
    assert_eq!(max.channels, 1);
    assert!((eco.target_rtf - 0.05).abs() < 1e-6);
    assert!((max.target_rtf - 0.20).abs() < 1e-6);
    assert!(
        eco.estimated_latency_ms <= 25.0
            && (eco.estimated_latency_ms - eco.target_latency_ms) <= 0.0,
        "NFR-001 Eco latency budget breached: {}",
        eco.estimated_latency_ms
    );
    assert!(
        max.estimated_latency_ms <= 35.0
            && (max.estimated_latency_ms - max.target_latency_ms) <= 0.0,
        "NFR-001 Max latency budget breached: {}",
        max.estimated_latency_ms
    );

    if !cfg!(debug_assertions) {
        assert!(
            eco.passed && eco.rtf <= 0.05,
            "NFR-004 Eco RTF breached: {:.4}",
            eco.rtf
        );
        assert!(
            max.passed && max.rtf <= 0.20,
            "NFR-004 Max RTF breached: {:.4}",
            max.rtf
        );
    }

    // Invalid channels (> 3) must exit with code 2
    let bad = Command::new(cli_exe())
        .env("NOISEX_LOG_DIR", temp.path().join("logs"))
        .args(["bench", "--channels", "9"])
        .output()
        .expect("run invalid channels bench");
    assert_eq!(bad.status.code(), Some(2));
}
