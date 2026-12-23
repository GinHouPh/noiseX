//! TASK-026 (`CR-007` item 4): dependency hygiene invariants for `noisex-dsp`.
//!
//! The crate must not declare dependencies its sources do not use. This test
//! pins the manifest so a reintroduced unused edge fails CI instead of only
//! emitting a `cargo::unused_dependencies` warning.

use std::fs;

/// Extracts the `[dependencies]` section (up to the next section header) verbatim.
fn dependencies_section(manifest: &str) -> &str {
    let start = manifest
        .find("[dependencies]")
        .expect("manifest must have a [dependencies] section");
    let rest = &manifest[start + "[dependencies]".len()..];
    let end = rest.find("\n[").map(|i| i + 1).unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn test_no_unused_declared_dependencies_in_noisex_dsp() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read Cargo.toml");
    let section = dependencies_section(&manifest);
    assert!(
        !section.lines().any(|line| line.trim().starts_with("thiserror")),
        "`thiserror` is unused in noisex-dsp sources and must not be declared in [dependencies] (`CR-007` item 4)"
    );
}
