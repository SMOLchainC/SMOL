// Builds mldsa-native (ML-DSA-65, portable C), the signature library the node uses.
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    // The node is in node/ in the published repository, in core/ in the development tree.
    let dir = [
        "../node/src/mldsa-native/mldsa",
        "../core/src/mldsa-native/mldsa",
    ]
    .iter()
    .map(|p| root.join(p))
    .find(|p| p.join("mldsa_native.c").exists())
    .expect("mldsa-native not found next to the wallet (node/src/mldsa-native)");
    cc::Build::new()
        .file(dir.join("mldsa_native.c"))
        .include(&dir)
        .define("MLD_CONFIG_PARAMETER_SET", "65")
        .define("MLD_CONFIG_NAMESPACE_PREFIX", "smol_mldsa")
        .define("MLD_CONFIG_NO_RANDOMIZED_API", None)
        .warnings(false)
        .compile("smol_mldsa");
    println!("cargo:rerun-if-changed={}", dir.display());
}
