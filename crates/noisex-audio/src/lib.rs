#![deny(unsafe_op_in_unsafe_fn)]

pub mod backend;
pub mod cpal_backend;
pub mod mmcss;
pub mod mock;

pub use backend::{
    detect_virtual_cable_group, ActiveStreamHandle, AudioBackend, AudioBackendError,
    AudioEndpointInfo, AudioHostKind, EndpointDirection, InputSamplesCallback,
    NegotiatedStreamInfo, OutputRenderCallback, StreamErrorCallback, StreamOpenParams,
};
pub use cpal_backend::CpalAudioBackend;
pub use mmcss::MmcssGuard;
pub use mock::MockAudioBackend;

/// Returns the canonical crate boundary identifier for workspace DAG verification.
pub const fn crate_boundary_id() -> &'static str {
    "noisex-audio"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-audio");
        assert_eq!(noisex_dsp::crate_boundary_id(), "noisex-dsp");
    }
}
