//! TASK-027 (`CR-007` item 2): release-readiness invariants for the `v1.1.0` RC.
//!
//! Pins the workspace version to the `v1.1` release line (v1.0.0 shipped as
//! `0.1.0`) and requires a reproducible, never-publishing packaging script for
//! the portable ZIP. Tagging and GitHub Releases remain human-gated per the
//! `CR-007` decision.

use std::fs;
use std::path::Path;

#[test]
fn test_workspace_version_matches_release_line_1_1() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        version.starts_with("1.1."),
        "workspace version must be on the v1.1 release line (`CR-007` item 2); found {version}"
    );
}

#[test]
fn test_release_packaging_script_exists_and_hashes_zip() {
    let script_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/release/package_release.ps1");
    let script = fs::read_to_string(&script_path)
        .expect("scripts/release/package_release.ps1 must exist (`CR-007` item 2)");
    assert!(
        script.contains("SHA256"),
        "packaging script must emit a SHA-256 checksum for the ZIP"
    );
    assert!(
        script.contains("noiseX-"),
        "ZIP must be named noiseX-<version>-x86_64-pc-windows-msvc.zip"
    );
    assert!(
        script.contains("x86_64-pc-windows-msvc.zip"),
        "ZIP must carry the target-triple suffix"
    );
    assert!(
        script.contains("26214400"),
        "packaging script must assert the exe-size budget < 25 MB (26,214,400 bytes)"
    );
    assert!(
        !script.contains("git push"),
        "packaging script must never publish (tag/Release are human-gated per `CR-007`)"
    );
    assert!(
        !script.to_ascii_lowercase().contains("gh release"),
        "packaging script must never publish (tag/Release are human-gated per `CR-007`)"
    );
}
