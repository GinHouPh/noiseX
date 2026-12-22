use noisex_app::hotkeys::HotkeyController;
use noisex_app::startup::{
    is_launch_at_login_registered, parse_minimized_arg, registered_launch_value,
    set_launch_at_login,
};
use noisex_app::{MainCompactWindow, SingleInstanceGuard};
use noisex_audio::{AudioBackend, MockAudioBackend};
use noisex_core::{save_config, AppConfig, EngineController, PipelineStatus};

#[test]
fn test_dr011_login_launch_registers_hkcu_run_minimized_and_starts_hidden() {
    let exe = std::env::current_exe().expect("current exe path");

    // Clean slate, then enable: HKCU Run value must carry "<exe>" --minimized.
    let _ = set_launch_at_login(false, &exe);
    set_launch_at_login(true, &exe).expect("enable login launch");
    assert!(is_launch_at_login_registered(&exe));
    let value = registered_launch_value().expect("run value present");
    assert!(
        value.contains("--minimized"),
        "Run value must launch minimized: {value}"
    );
    assert!(
        value.contains(&exe.to_string_lossy().to_string()),
        "Run value must carry the exe path: {value}"
    );
    set_launch_at_login(false, &exe).expect("disable login launch");
    assert!(!is_launch_at_login_registered(&exe));

    // Argument parsing for the login launch.
    assert!(parse_minimized_arg(&["noiseX.exe", "--minimized"]));
    assert!(!parse_minimized_arg(&["noiseX.exe"]));

    // --minimized boots hidden to tray without drawing (auto_start off by default).
    let dir = tempfile::tempdir().expect("tempdir");
    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        dir.path().join("config.toml"),
    );
    let mut window = MainCompactWindow::new(handle);
    window.apply_launch_args(true);
    assert!(!window.should_draw(), "minimized launch must start hidden");
    let draws = window.draw_count();
    window.on_hidden_tick();
    assert_eq!(window.draw_count(), draws, "hidden boot must not draw");

    // With auto_start_pipelines persisted, minimized launch also starts pipelines.
    let dir2 = tempfile::tempdir().expect("tempdir2");
    let cfg_path2 = dir2.path().join("config.toml");
    let mut cfg = AppConfig {
        auto_start_pipelines: true,
        ..Default::default()
    };
    cfg.seed_first_run_endpoints(
        &MockAudioBackend::default_desktop_setup()
            .list_endpoints(None)
            .expect("list"),
    );
    save_config(&cfg_path2, &cfg).expect("seed config");
    let handle2 = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        cfg_path2,
    );
    let mut window2 = MainCompactWindow::new(handle2);
    window2.apply_launch_args(true);
    assert!(!window2.should_draw());
    assert_eq!(
        window2.engine.read_telemetry_snapshot().outbound_tx.status,
        PipelineStatus::Running,
        "auto_start_pipelines must start TX on minimized launch"
    );
    window2.engine.stop_engine().expect("stop");
}

#[test]
fn test_hotkey_registration_failure_is_nonblocking_and_keeps_previous_binding() {
    let mut ctl = HotkeyController::new();

    // Unparseable chord: error returned, previous (empty) bindings retained, no panic.
    let err = ctl
        .apply_bindings("Ctrl++B", "Ctrl+Alt+M")
        .expect_err("invalid chord must be rejected");
    assert!(!err.message.is_empty());
    assert_eq!(ctl.bindings(), ("", ""));

    // Duplicate chord for both actions: rejected, previous bindings kept.
    let first = ctl.apply_bindings("Ctrl+Alt+B", "Ctrl+Alt+M");
    let before: (String, String) = {
        let (b, m) = ctl.bindings();
        (b.to_string(), m.to_string())
    };
    let dup = ctl.apply_bindings("Ctrl+Alt+B", "ctrl+alt+b");
    assert!(dup.is_err(), "duplicate chord must be rejected");
    assert_eq!(
        ctl.bindings(),
        (before.0.as_str(), before.1.as_str()),
        "failed rebind must keep previous bindings"
    );
    if first.is_ok() {
        assert_eq!(before.0, "Ctrl+Alt+B");
        assert_eq!(before.1, "Ctrl+Alt+M");
    }

    // Polling with no OS events is a harmless no-op.
    let _ = ctl.poll_action();
}

#[test]
fn test_minimized_second_launch_exits_without_unhiding() {
    let dir = tempfile::tempdir().expect("tempdir");
    let guard_dir = dir.path().join("noiseX-instance");
    let guard = SingleInstanceGuard::acquire(&guard_dir).expect("guard");

    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        dir.path().join("config.toml"),
    );
    let mut window = MainCompactWindow::new(handle);
    window.set_instance_guard(guard);
    window.apply_launch_args(true);
    assert!(!window.should_draw());

    // Second launch WITH --minimized: signal consumed, window stays hidden.
    SingleInstanceGuard::wake_existing_minimized(&guard_dir);
    window.on_hidden_tick();
    assert!(
        !window.should_draw(),
        "minimized second launch must not unhide the window"
    );

    // Plain second launch still restores the window (DR-008).
    SingleInstanceGuard::wake_existing(&guard_dir);
    window.on_hidden_tick();
    assert!(window.should_draw(), "plain wakeup must unhide the window");
}
