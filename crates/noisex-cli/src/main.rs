#![forbid(unsafe_code)]

mod processor;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use noisex_audio::{
    AudioBackend, AudioBackendError, AudioEndpointInfo, AudioHostKind, CpalAudioBackend,
    MockAudioBackend,
};
use noisex_core::{ConfigPaths, RxChannelMode};
use noisex_dsp::DenoiserProfile;
use tracing_subscriber::EnvFilter;

/// Returns the canonical CLI binary boundary identifier for workspace DAG verification.
const fn cli_boundary_id() -> &'static str {
    "noisex-cli"
}

#[derive(Debug, Parser)]
#[command(
    name = "noisex-cli",
    version,
    about = "noiseX offline WAV processor, RTF/latency benchmark & audio endpoint CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum HostFilterArg {
    Wasapi,
    Asio,
    All,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ProfileArg {
    Eco,
    Max,
}

impl From<ProfileArg> for DenoiserProfile {
    fn from(value: ProfileArg) -> Self {
        match value {
            ProfileArg::Eco => Self::Eco,
            ProfileArg::Max => Self::Max,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum BenchProfileArg {
    Eco,
    Max,
    Both,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum RxModeArg {
    #[value(name = "mono_centered")]
    MonoCentered,
    #[value(name = "dual_stereo")]
    DualStereo,
}

impl From<RxModeArg> for RxChannelMode {
    fn from(value: RxModeArg) -> Self {
        match value {
            RxModeArg::MonoCentered => Self::MonoCentered,
            RxModeArg::DualStereo => Self::DualStereo,
        }
    }
}

#[derive(Debug, clap::Args)]
struct ProcessCmdArgs {
    #[arg(short, long)]
    input: PathBuf,
    #[arg(short, long)]
    output: PathBuf,
    #[arg(long, value_enum, default_value_t = ProfileArg::Eco)]
    profile: ProfileArg,
    #[arg(long, default_value_t = 0.85)]
    strength: f32,
    #[arg(long)]
    no_hpf: bool,
    #[arg(long, allow_hyphen_values = true, default_value_t = -50.0)]
    gate_dbfs: f32,
    #[arg(long, value_enum, default_value_t = RxModeArg::MonoCentered)]
    rx_mode: RxModeArg,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Enumerate available Windows audio capture and render endpoints.
    Devices {
        /// Filter by audio host backend.
        #[arg(long, value_enum, default_value_t = HostFilterArg::All)]
        host: HostFilterArg,
        /// Emit strict UTF-8 JSON array of AudioEndpointInfo.
        #[arg(long)]
        json: bool,
    },
    /// Process a WAV file offline through the AdaptiveResampler + Hybrid DSP Chain.
    Process(ProcessCmdArgs),
    /// Benchmark steady-state Real-Time Factor (RTF) and CR-005 pipeline latency.
    Bench {
        #[arg(long, value_enum, default_value_t = BenchProfileArg::Both)]
        profile: BenchProfileArg,
        #[arg(long, default_value_t = 1)]
        channels: usize,
        #[arg(long, default_value_t = 10)]
        duration_secs: usize,
        #[arg(long)]
        input: Option<PathBuf>,
        #[arg(long)]
        assert_budgets: bool,
        #[arg(long)]
        json: bool,
    },
}

fn init_logging() -> Option<tracing_appender::non_blocking::WorkerGuard> {
    let log_dir = ConfigPaths::resolve_log_dir();
    if std::fs::create_dir_all(&log_dir).is_ok() {
        let appender = tracing_appender::rolling::never(&log_dir, "noisex-cli.log");
        let (non_blocking, guard) = tracing_appender::non_blocking(appender);
        let filter =
            EnvFilter::try_from_env("NOISEX_LOG_LEVEL").unwrap_or_else(|_| EnvFilter::new("warn"));
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_writer(non_blocking)
            .with_ansi(false)
            .try_init();
        Some(guard)
    } else {
        None
    }
}

fn select_cli_backend() -> Box<dyn AudioBackend> {
    if std::env::var("NOISEX_USE_MOCK_AUDIO").ok().as_deref() == Some("1") {
        Box::new(MockAudioBackend::default_desktop_setup())
    } else {
        Box::new(CpalAudioBackend::new())
    }
}

fn run_devices(host: HostFilterArg, json: bool) -> ExitCode {
    let _ = cli_boundary_id();
    let backend = select_cli_backend();
    let host_filter = match host {
        HostFilterArg::Wasapi => Some(AudioHostKind::Wasapi),
        HostFilterArg::Asio => Some(AudioHostKind::Asio),
        HostFilterArg::All => None,
    };

    let endpoints: Vec<AudioEndpointInfo> = match backend.list_endpoints(host_filter) {
        Ok(list) => list,
        Err(AudioBackendError::AsioUnavailable) => {
            eprintln!(
                "[ERR_ASIO_UNAVAILABLE] ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support)."
            );
            return ExitCode::from(2);
        }
        Err(err) => {
            eprintln!("[ERR_ENDPOINT_OPEN_FAILED] {err}");
            return ExitCode::from(2);
        }
    };

    if json {
        match serde_json::to_string_pretty(&endpoints) {
            Ok(payload) => println!("{payload}"),
            Err(err) => {
                eprintln!("[ERR_CLI_IO] Failed to serialize devices JSON: {err}");
                return ExitCode::from(2);
            }
        }
    } else if endpoints.is_empty() {
        println!("No audio endpoints detected on host.");
    } else {
        for ep in &endpoints {
            let badge = if ep.is_virtual_cable {
                " (Virtual Cable)"
            } else {
                ""
            };
            println!(
                "{:<8} {:<8} {:>6} Hz  {} ch  {} [{}]{}",
                format!("{:?}", ep.host).to_lowercase(),
                format!("{:?}", ep.direction).to_lowercase(),
                ep.default_sample_rate_hz,
                ep.max_channels,
                ep.display_name,
                ep.device_id,
                badge
            );
        }
    }

    ExitCode::SUCCESS
}

fn run_process(args: &ProcessCmdArgs) -> ExitCode {
    match processor::process_wav_file(
        &args.input,
        &args.output,
        args.profile.into(),
        args.strength,
        !args.no_hpf,
        args.gate_dbfs,
        args.rx_mode.into(),
    ) {
        Ok(rep) => {
            if args.json {
                match serde_json::to_string_pretty(&rep) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("[ERR_CLI_IO] JSON serialization failed: {e}");
                        return ExitCode::from(2);
                    }
                }
            } else {
                println!(
                    "Processed {} frames | Input: {:.1} dBFS | Output: {:.1} dBFS | Noise Floor Reduction: {:.1} dB | Peak: {:.2} dBFS | RTF: {:.4}",
                    rep.frames_processed,
                    rep.input_rms_dbfs,
                    rep.output_rms_dbfs,
                    rep.noise_floor_reduction_db,
                    rep.peak_dbfs,
                    rep.rtf
                );
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(2)
        }
    }
}

fn run_bench(
    profile: BenchProfileArg,
    channels: usize,
    duration_secs: usize,
    input: Option<PathBuf>,
    assert_budgets: bool,
    json: bool,
) -> ExitCode {
    if let Some(ref in_path) = input {
        if !in_path.exists() {
            eprintln!(
                "[ERR_CLI_IO] Optional benchmark input WAV '{}' does not exist.",
                in_path.display()
            );
            return ExitCode::from(2);
        }
    }

    let targets = match profile {
        BenchProfileArg::Eco => vec![DenoiserProfile::Eco],
        BenchProfileArg::Max => vec![DenoiserProfile::Max],
        BenchProfileArg::Both => vec![DenoiserProfile::Eco, DenoiserProfile::Max],
    };

    let mut reports = Vec::with_capacity(targets.len());
    for p in targets {
        match processor::run_benchmark(p, channels, duration_secs, input.as_deref()) {
            Ok(rep) => reports.push(rep),
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::from(2);
            }
        }
    }

    if json {
        match serde_json::to_string_pretty(&reports) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("[ERR_CLI_IO] JSON serialization failed: {e}");
                return ExitCode::from(2);
            }
        }
    } else {
        for rep in &reports {
            let verdict = if rep.passed { "PASS" } else { "FAIL" };
            println!(
                "[{verdict}] profile={:<4} channels={} rtf={:.4} (target <= {:.2}) latency={:.1} ms (target <= {:.1} ms) zero_nans={}",
                rep.profile,
                rep.channels,
                rep.rtf,
                rep.target_rtf,
                rep.estimated_latency_ms,
                rep.target_latency_ms,
                rep.zero_nans
            );
        }
    }

    if assert_budgets {
        for rep in &reports {
            if !rep.passed {
                eprintln!(
                    "Budget assertion failed for profile '{}': rtf={:.4} (max {:.2}), latency={:.1} ms (max {:.1} ms), zero_nans={}",
                    rep.profile,
                    rep.rtf,
                    rep.target_rtf,
                    rep.estimated_latency_ms,
                    rep.target_latency_ms,
                    rep.zero_nans
                );
                return ExitCode::from(1);
            }
        }
    }

    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let _log_guard = init_logging();
    let cli = Cli::try_parse();
    let cli = match cli {
        Ok(parsed) => parsed,
        Err(err) => {
            let _ = err.print();
            let code = if err.use_stderr() { 2 } else { 0 };
            return ExitCode::from(code);
        }
    };

    match cli.command {
        Commands::Devices { host, json } => run_devices(host, json),
        Commands::Process(ref args) => run_process(args),
        Commands::Bench {
            profile,
            channels,
            duration_secs,
            input,
            assert_budgets,
            json,
        } => run_bench(
            profile,
            channels,
            duration_secs,
            input,
            assert_budgets,
            json,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noisex_core::{EngineErrorCode, RxChannelMode};
    use noisex_dsp::DenoiserProfile;

    #[test]
    fn test_cli_crate_boundary() {
        assert_eq!(cli_boundary_id(), "noisex-cli");
        assert_eq!(noisex_core::crate_boundary_id(), "noisex-core");
    }

    #[test]
    fn test_generate_committed_wav_fixtures_if_missing() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let fixtures_dir = manifest_dir
            .join("..")
            .join("..")
            .join("tests")
            .join("fixtures");
        let f_48k = fixtures_dir.join("noisy_speech_48k_mono.wav");
        let f_44k = fixtures_dir.join("noisy_speech_44k1_stereo.wav");
        let f_empty = fixtures_dir.join("empty_0frames.wav");

        if !f_48k.exists() {
            processor::write_synthetic_noisy_wav(&f_48k, 48_000, 1, 250)
                .expect("write 48k fixture");
        }
        if !f_44k.exists() {
            processor::write_synthetic_noisy_wav(&f_44k, 44_100, 2, 200)
                .expect("write 44.1k stereo fixture");
        }
        if !f_empty.exists() {
            processor::write_synthetic_noisy_wav(&f_empty, 48_000, 1, 0)
                .expect("write 0-frame fixture");
        }
        assert!(f_48k.exists() && f_44k.exists() && f_empty.exists());
    }

    #[test]
    fn test_process_wav_48k_and_44k1_and_error_cases() {
        let dir = tempfile::tempdir().expect("tempdir");
        let in_48k = dir.path().join("noisy_48k.wav");
        let out_48k = dir.path().join("clean_48k.wav");
        processor::write_synthetic_noisy_wav(&in_48k, 48_000, 1, 250).expect("write 48k fixture");

        // Negative: input == output path collision must fail with ErrCliIo
        let same_err = processor::process_wav_file(
            &in_48k,
            &in_48k,
            DenoiserProfile::Eco,
            1.0,
            true,
            -50.0,
            RxChannelMode::MonoCentered,
        )
        .expect_err("input == output must be rejected");
        assert_eq!(same_err.code, EngineErrorCode::ErrCliIo);

        // Positive 48 kHz mono processing
        let rep_48k = processor::process_wav_file(
            &in_48k,
            &out_48k,
            DenoiserProfile::Max,
            1.0,
            true,
            -45.0,
            RxChannelMode::MonoCentered,
        )
        .expect("process 48k wav");
        assert!(rep_48k.frames_processed > 0);
        assert!(
            rep_48k.noise_floor_reduction_db >= 18.0,
            "expected >= 18 dB reduction, got {}",
            rep_48k.noise_floor_reduction_db
        );
        assert!(rep_48k.peak_dbfs <= -0.099);

        // Positive 44.1 kHz stereo DualStereo processing via AdaptiveResampler
        let in_44k = dir.path().join("noisy_44k1.wav");
        let out_44k = dir.path().join("clean_44k1.wav");
        processor::write_synthetic_noisy_wav(&in_44k, 44_100, 2, 150).expect("write 44.1k fixture");
        let rep_44k = processor::process_wav_file(
            &in_44k,
            &out_44k,
            DenoiserProfile::Eco,
            0.9,
            true,
            -45.0,
            RxChannelMode::DualStereo,
        )
        .expect("process 44.1k stereo wav");
        assert!(rep_44k.frames_processed > 0);

        // Negative: missing input file
        let missing_err = processor::process_wav_file(
            &dir.path().join("does_not_exist.wav"),
            &out_48k,
            DenoiserProfile::Eco,
            0.85,
            true,
            -50.0,
            RxChannelMode::MonoCentered,
        )
        .expect_err("missing input must fail");
        assert_eq!(missing_err.code, EngineErrorCode::ErrCliIo);

        // Negative: corrupt WAV header
        let corrupt = dir.path().join("corrupt.wav");
        std::fs::write(&corrupt, b"NOT_A_RIFF_WAV_FILE").expect("write corrupt");
        let corrupt_err = processor::process_wav_file(
            &corrupt,
            &out_48k,
            DenoiserProfile::Eco,
            0.85,
            true,
            -50.0,
            RxChannelMode::MonoCentered,
        )
        .expect_err("corrupt wav must fail");
        assert_eq!(corrupt_err.code, EngineErrorCode::ErrInvalidWav);

        // Edge: 0-frame empty WAV must not panic with division by zero
        let empty_in = dir.path().join("empty.wav");
        let empty_out = dir.path().join("empty_out.wav");
        processor::write_synthetic_noisy_wav(&empty_in, 48_000, 1, 0).expect("write 0-frame wav");
        let rep_empty = processor::process_wav_file(
            &empty_in,
            &empty_out,
            DenoiserProfile::Eco,
            0.85,
            true,
            -50.0,
            RxChannelMode::MonoCentered,
        )
        .expect("0-frame wav must succeed cleanly");
        assert_eq!(rep_empty.frames_processed, 0);
        assert!(rep_empty.input_rms_dbfs.is_finite());
        assert!(rep_empty.rtf.is_finite());
    }
}
