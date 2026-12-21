#![forbid(unsafe_code)]

/// Returns the canonical CLI binary boundary identifier for workspace DAG verification.
const fn cli_boundary_id() -> &'static str {
    "noisex-cli"
}

fn main() {
    let _ = (cli_boundary_id(), noisex_core::crate_boundary_id());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_crate_boundary() {
        assert_eq!(cli_boundary_id(), "noisex-cli");
        assert_eq!(noisex_core::crate_boundary_id(), "noisex-core");
    }
}
