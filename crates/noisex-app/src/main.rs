#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use noisex_app::MainCompactWindow;
use noisex_audio::MockAudioBackend;
use noisex_core::{ConfigPaths, EngineController};
use tracing_subscriber::EnvFilter;

fn init_logging() -> Option<tracing_appender::non_blocking::WorkerGuard> {
    let log_dir = ConfigPaths::resolve_log_dir();
    if std::fs::create_dir_all(&log_dir).is_ok() {
        let appender = tracing_appender::rolling::never(&log_dir, "noisex.log");
        let (non_blocking, guard) = tracing_appender::non_blocking(appender);
        let filter =
            EnvFilter::try_from_env("NOISEX_LOG_LEVEL").unwrap_or_else(|_| EnvFilter::new("info"));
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

fn main() -> eframe::Result {
    let _log_guard = init_logging();
    let _ = tray_icon::TrayIconEvent::receiver();

    let cfg_path = ConfigPaths::resolve_config_path();
    let backend = Box::new(MockAudioBackend::default_desktop_setup());
    let engine = EngineController::spawn(backend, cfg_path);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 560.0])
            .with_min_inner_size([380.0, 500.0])
            .with_title("noiseX"),
        ..eframe::NativeOptions::default()
    };

    eframe::run_native(
        "noiseX",
        options,
        Box::new(move |_cc| Ok(Box::new(MainCompactWindow::new(engine)))),
    )
}
