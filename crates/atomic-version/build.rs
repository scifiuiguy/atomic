use std::path::Path;

fn main() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let version_path = manifest.join("../../VERSION");
    let version = std::fs::read_to_string(&version_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", version_path.display()));
    let version = version.trim();
    println!("cargo:rerun-if-changed={}", version_path.display());
    println!("cargo:rustc-env=ATOMIC_VERSION={version}");
}