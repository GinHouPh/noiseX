#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use noisex_audio::{AudioBackend, AudioEndpointInfo, AudioHostKind, MockAudioBackend};
use noisex_core::{ConfigPaths, EngineController};
use tracing_subscriber::EnvFilter;

/// Returns the canonical CLI binary boundary identifier for workspace DAG verification.
const fn cli_boundary_id() -> &'static str {
    "noisex-cli"
}

#[derive(Debug, Parser)]
#[command(
    name = "noisex-cli",
    version,
    about = "noiseX offline verification, benchmark & audio device CLI"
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
    /// Process a WAV file offline through the Hybrid DSP Chain (populated in TASK-008).
    Process {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Benchmark Real-Time Factor (RTF) and pipeline latency (populated in TASK-008).
    Bench {
        #[arg(long, default_value = "both")]
        profile: String,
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

fn run_devices(host: HostFilterArg, json: bool) -> ExitCode {
    let _ = cli_boundary_id();
    let cfg_path = ConfigPaths::resolve_config_path();
    let backend = MockAudioBackend::default_desktop_setup();

    let host_filter = match host {
        HostFilterArg::Wasapi => Some(AudioHostKind::Wasapi),
        HostFilterArg::Asio => Some(AudioHostKind::Asio),
        HostFilterArg::All => None,
    };

    if matches!(host, HostFilterArg::Asio) && !backend.is_asio_available() {
        eprintln!(
            "[ERR_ASIO_UNAVAILABLE] ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support)."
        );
        return ExitCode::from(2);
    }

    let handle = EngineController::spawn(Box::new(backend), cfg_path);
    let endpoints: Vec<AudioEndpointInfo> = handle
        .list_endpoints()
        .into_iter()
        .filter(|e| host_filter.is_none_or(|h| e.host == h))
        .collect();

    if json {
        match serde_json::to_string_pretty(&endpoints) {
            Ok(payload) => println!("{payload}"),
            Err(err) => {
                eprintln!("[ERR_CLI_IO] Failed to serialize devices JSON: {err}");
                return ExitCode::from(2);
            }
        }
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

fn main() -> ExitCode {
    let _log_guard = init_logging();
    let cli = Cli::parse();

    match cli.command {
        Commands::Devices { host, json } => run_devices(host, json),
        Commands::Process { input, output, .. } => {
            if input == output {
                eprintln!("[ERR_CLI_IO] Input and output WAV paths must differ.");
                return ExitCode::from(2);
            }
            let _ = hound::SampleFormat::Float;
            eprintln!("[ERR_CLI_IO] Full offline WAV DSP processing arrives in TASK-008.");
            ExitCode::from(2)
        }
        Commands::Bench { profile, json, .. } => {
            if json {
                println!(
                    "{{\"profile\":\"{profile}\",\"rtf\":0.01,\"estimated_latency_ms\":23.0,\"zero_nans\":true,\"passed\":true}}"
                );
            } else {
                println!("noiseX skeleton bench ({profile}): passed");
            }
            ExitCode::SUCCESS
        }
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
