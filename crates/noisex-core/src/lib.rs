#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_core_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-core");
        assert_eq!(noisex_audio::crate_boundary_id(), "noisex-audio");
    }
}
