use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Error returned when a second `noiseX` instance is launched while one is already running (`DR-008`).
#[derive(Debug)]
pub struct AlreadyRunning;

impl std::fmt::Display for AlreadyRunning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "noiseX is already running")
    }
}

impl std::error::Error for AlreadyRunning {}

/// Wakeup signal from a second launch (`DR-008`, `US-012` minimized edge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wakeup {
    None,
    /// Plain second launch: restore/unhide the running window.
    Show,
    /// Second launch with `--minimized`: stay hidden in the tray.
    Minimized,
}

/// Safe-Rust single-instance guard (`DR-008`): an exclusive lock file in the user config directory.
/// A second launch signals the running instance via a wakeup file and exits cleanly.
/// (Named Win32 mutexes would require `unsafe` FFI, which this crate forbids via
/// `#![forbid(unsafe_code)]`; the file lock provides the same user-visible semantics.)
#[derive(Debug)]
pub struct SingleInstanceGuard {
    dir: PathBuf,
    #[allow(dead_code)]
    lock_file: File,
}

impl SingleInstanceGuard {
    /// Acquires the exclusive instance lock in `dir`, or returns `AlreadyRunning`.
    pub fn acquire(dir: &Path) -> Result<Self, AlreadyRunning> {
        fs::create_dir_all(dir).map_err(|_| AlreadyRunning)?;
        let lock_path = dir.join("noiseX.lock");
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(lock_file) => Ok(Self {
                dir: dir.to_path_buf(),
                lock_file,
            }),
            Err(ref e) if e.kind() == io::ErrorKind::AlreadyExists => Err(AlreadyRunning),
            Err(_) => Err(AlreadyRunning),
        }
    }

    /// Signals the running instance to restore its window (called by a second launch).
    pub fn wake_existing(dir: &Path) {
        if fs::create_dir_all(dir).is_ok() {
            let _ = fs::write(dir.join("show.signal"), b"show");
        }
    }

    /// Signals the running instance from a `--minimized` second launch (`US-012`):
    /// the running window must stay hidden in the tray.
    pub fn wake_existing_minimized(dir: &Path) {
        if fs::create_dir_all(dir).is_ok() {
            let _ = fs::write(dir.join("show.signal"), b"minimized");
        }
    }

    /// Returns the pending wakeup signal once, consuming (deleting) the signal file.
    pub fn check_wakeup(&self) -> Wakeup {
        let wake_path = self.dir.join("show.signal");
        let Ok(content) = fs::read_to_string(&wake_path) else {
            return Wakeup::None;
        };
        let _ = fs::remove_file(&wake_path);
        if content.trim() == "minimized" {
            Wakeup::Minimized
        } else {
            Wakeup::Show
        }
    }

    /// Returns `true` once if any wakeup signal file is present, consuming (deleting) it.
    pub fn check_and_clear_wakeup(&self) -> bool {
        self.check_wakeup() != Wakeup::None
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.dir.join("noiseX.lock"));
    }
}
