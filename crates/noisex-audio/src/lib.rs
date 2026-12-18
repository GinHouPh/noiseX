#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-audio");
        assert_eq!(noisex_dsp::crate_boundary_id(), "noisex-dsp");
    }
}
