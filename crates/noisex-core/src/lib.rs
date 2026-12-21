#![forbid(unsafe_code)]

/// Returns the canonical crate boundary identifier for workspace DAG verification.
pub const fn crate_boundary_id() -> &'static str {
    "noisex-core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_core_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-core");
        assert_eq!(noisex_audio::crate_boundary_id(), "noisex-audio");
    }
}
