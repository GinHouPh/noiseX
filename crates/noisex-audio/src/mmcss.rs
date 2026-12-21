use windows::core::w;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW,
};

/// Sole audited Win32 `unsafe` FFI wrapper registering a real-time DSP worker thread
/// with Windows MMCSS `"Pro Audio"` scheduler priority (`ADR-004`, `T-005`).
pub struct MmcssGuard {
    handle: Option<HANDLE>,
}

impl MmcssGuard {
    /// Requests Windows MMCSS `"Pro Audio"` thread boost; degrades gracefully with a warning if denied.
    pub fn enter_pro_audio() -> Self {
        let mut task_index = 0_u32;
        // SAFETY: Passing a static null-terminated UTF-16 literal "Pro Audio" and a valid stack u32 pointer.
        let result = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task_index) };
        match result {
            Ok(handle) if !handle.is_invalid() => Self {
                handle: Some(handle),
            },
            _ => {
                tracing::warn!(
                    "MMCSS Pro Audio registration unavailable; continuing on standard thread"
                );
                Self { handle: None }
            }
        }
    }
}

impl Drop for MmcssGuard {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            // SAFETY: `handle` was returned by `AvSetMmThreadCharacteristicsW` on this thread.
            let _ = unsafe { AvRevertMmThreadCharacteristics(handle) };
        }
    }
}
