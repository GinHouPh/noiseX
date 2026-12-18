#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_crate_boundary() {
        assert_eq!(crate_boundary_id(), "noisex-app");
        assert_eq!(noisex_core::crate_boundary_id(), "noisex-core");
    }
}
