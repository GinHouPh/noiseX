#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsp_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-dsp");
    }
}
