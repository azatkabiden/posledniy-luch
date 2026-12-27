// `metal`: the direct path through Metal. Everywhere except Macs with Apple Silicon the portable engine is
// used.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(metal)");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "macos" && var("CARGO_CFG_TARGET_ARCH") == "aarch64" && std::env::var_os("CARGO_FEATURE_PORTABLE").is_none() {
        println!("cargo:rustc-cfg=metal");
    }
    // Windows gives the main thread 1 MB of stack against 8 MB on Mac and Linux: too little for loading.
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }
    #[cfg(windows)]
    if var("CARGO_CFG_TARGET_OS") == "windows" {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/luch.ico").set("ProductName", "Последний луч").set("FileDescription", "Последний луч");
        if let Err(e) = r.compile() {
            println!("cargo:warning=the game will build without an icon: {e}");
        }
    }
}
