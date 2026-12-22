use std::sync::Arc;
use std::time::{Duration, Instant};

use noisex_app::{MainCompactWindow, SingleInstanceGuard};
use noisex_audio::MockAudioBackend;
use noisex_core::EngineController;

#[test]
fn test_dr008_second_instance_guard_rejects_and_wakeup_signals_first() {
    let dir = tempfile::tempdir().expect("tempdir");
    let guard_dir = dir.path().join("noiseX-instance");

    let first = SingleInstanceGuard::acquire(&guard_dir).expect("first instance acquires guard");

    let second = SingleInstanceGuard::acquire(&guard_dir);
    assert!(
        second.is_err(),
        "DR-008 violated: second instance must be rejected while first guard is held"
    );

    SingleInstanceGuard::wake_existing(&guard_dir);
    assert!(
        first.check_and_clear_wakeup(),
        "first instance must observe wakeup signal from second instance"
    );
    assert!(
        !first.check_and_clear_wakeup(),
        "wakeup signal must be consumed exactly once"
    );

    drop(first);
    let third = SingleInstanceGuard::acquire(&guard_dir)
        .expect("guard must be re-acquirable after first instance drops");
    drop(third);
}

#[test]
fn test_nfr005_hidden_window_tick_polls_without_drawing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let guard_dir = dir.path().join("noiseX-instance");
    let guard = SingleInstanceGuard::acquire(&guard_dir).expect("guard");

    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        dir.path().join("config.toml"),
    );
    let mut window = MainCompactWindow::new(handle);
    window.set_instance_guard(guard);

    window.window_visible = false;
    assert!(!window.should_draw());
    let draws_before = window.draw_count();
    window.on_hidden_tick();
    assert_eq!(
        window.draw_count(),
        draws_before,
        "NFR-005 violated: hidden-to-tray tick must not draw/repaint UI widgets"
    );

    // Wakeup signal from a second launch must restore the window on the hidden tick.
    SingleInstanceGuard::wake_existing(&guard_dir);
    window.on_hidden_tick();
    assert!(
        window.should_draw(),
        "hidden tick must restore window visibility on wakeup signal"
    );
}

#[test]
fn test_nfr012_cold_window_construction_under_800ms() {
    let dir = tempfile::tempdir().expect("tempdir");
    let t0 = Instant::now();
    let handle = EngineController::spawn(
        Box::new(MockAudioBackend::default_desktop_setup()),
        dir.path().join("config.toml"),
    );
    let _window = MainCompactWindow::new(handle);
    let elapsed = t0.elapsed();
    assert!(
        elapsed < Duration::from_millis(800),
        "NFR-012 violated: cold window construction took {elapsed:?} (> 800 ms)"
    );
    let _ = Arc::new(());
}
