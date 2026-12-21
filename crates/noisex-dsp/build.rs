use sha2::{Digest, Sha256};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // T-004: Build-time SHA-256 verification hook for embedded neural weights (populated in TASK-007).
    let mut hasher = Sha256::new();
    hasher.update(b"noisex-dsp-bootstrap-v1");
    let _digest = hasher.finalize();
}
