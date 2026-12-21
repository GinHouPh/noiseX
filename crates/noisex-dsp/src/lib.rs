#![forbid(unsafe_code)]

/// Returns the canonical crate boundary identifier for workspace DAG verification.
pub const fn crate_boundary_id() -> &'static str {
    "noisex-dsp"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsp_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-dsp");
    }
}
