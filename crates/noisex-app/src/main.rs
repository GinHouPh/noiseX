#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use eframe::egui;
use noisex_app::{startup, theme, MainCompactWindow, SingleInstanceGuard};
use noisex_audio::{AudioBackend, CpalAudioBackend, MockAudioBackend};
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
    let args: Vec<String> = std::env::args().collect();
    let minimized = startup::parse_minimized_arg(&args);

    let cfg_path = ConfigPaths::resolve_config_path();
    let guard_dir: PathBuf = cfg_path
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let instance_guard = match SingleInstanceGuard::acquire(&guard_dir) {
        Ok(guard) => guard,
        Err(_) => {
            // DR-008: second launch signals the running instance and exits cleanly.
            // A --minimized second launch must not unhide the window (US-012).
            if minimized {
                SingleInstanceGuard::wake_existing_minimized(&guard_dir);
            } else {
                SingleInstanceGuard::wake_existing(&guard_dir);
            }
            return Ok(());
        }
    };

    let backend: Box<dyn AudioBackend> =
        if std::env::var("NOISEX_USE_MOCK_AUDIO").ok().as_deref() == Some("1") {
            Box::new(MockAudioBackend::default_desktop_setup())
        } else {
            Box::new(CpalAudioBackend::new())
        };
    let engine = EngineController::spawn(backend, cfg_path);

    // US-012 self-heal: re-register a missing/stale login-launch Run value.
    if engine.current_config().launch_at_login {
        if let Ok(exe) = std::env::current_exe() {
            if !startup::ensure_login_launch_registration(&exe) {
                tracing::warn!("login auto-launch registration could not be healed");
            }
        }
    }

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
        Box::new(move |cc| {
            theme::apply_studio_dark_theme(&cc.egui_ctx);
            let mut window = MainCompactWindow::new(engine);
            window.set_instance_guard(instance_guard);
            window.apply_launch_args(minimized);
            if minimized {
                cc.egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
            Ok(Box::new(window))
        }),
    )
}
