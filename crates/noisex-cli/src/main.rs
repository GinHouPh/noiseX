#![forbid(unsafe_code)]

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_crate_boundary() {
        assert_eq!(cli_boundary_id(), "noisex-cli");
        assert_eq!(noisex_core::crate_boundary_id(), "noisex-core");
    }
}
