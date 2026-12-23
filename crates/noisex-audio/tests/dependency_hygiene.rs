//! TASK-026 (`CR-007` item 4): `noisex-dsp` is test-only in `noisex-audio`.
//!
//! The only use of `noisex_dsp` in this crate is the `#[cfg(test)]`
//! crate-boundary assertion (`src/lib.rs`), so the dependency must live under
//! `[dev-dependencies]`, keeping the non-test dependency graph minimal.

use std::fs;

#[test]
fn test_noisex_dsp_is_dev_dependency_only_in_noisex_audio() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read Cargo.toml");

    let deps_start = manifest
        .find("[dependencies]")
        .expect("manifest must have a [dependencies] section");
    let dev_start = manifest
        .find("[dev-dependencies]")
        .expect("noisex-audio must declare a [dev-dependencies] section (`CR-007` item 4)");
    assert!(
        deps_start < dev_start,
        "[dev-dependencies] must be declared after [dependencies]"
    );

    let deps_section = &manifest[deps_start..dev_start];
    assert!(
        !deps_section
            .lines()
            .any(|line| line.trim().starts_with("noisex-dsp")),
        "`noisex-dsp` is test-only in noisex-audio (crate-boundary assertion) and must live in [dev-dependencies]"
    );

    let dev_section = &manifest[dev_start..];
    assert!(
        dev_section
            .lines()
            .any(|line| line.trim().starts_with("noisex-dsp")),
        "the crate-boundary test needs `noisex-dsp` declared under [dev-dependencies]"
    );
}
