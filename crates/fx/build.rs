// `metal`: the direct path through Metal. Everywhere except Macs with Apple Silicon the portable engine is
// used.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(metal)");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "macos" && var("CARGO_CFG_TARGET_ARCH") == "aarch64" && std::env::var_os("CARGO_FEATURE_PORTABLE").is_none() {
        println!("cargo:rustc-cfg=metal");
    }
}
