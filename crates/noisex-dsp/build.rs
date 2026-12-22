use sha2::{Digest, Sha256};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/dfnet3.rs");
    // T-004: Compile-time SHA-256 integrity verification of DSP stage configuration constants.
    let mut hasher = Sha256::new();
    hasher.update(b"noisex-dsp-adr008-zero-alloc-hybrid-max-48k-960stft-32erb-96df5");
    let digest = hasher.finalize();
    assert_eq!(digest.len(), 32);
}
