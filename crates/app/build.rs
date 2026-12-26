// `metal`: прямой путь через Metal. Везде, кроме Mac с Apple Silicon, работает переносимый движок.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(metal)");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "macos" && var("CARGO_CFG_TARGET_ARCH") == "aarch64" && std::env::var_os("CARGO_FEATURE_PORTABLE").is_none() {
        println!("cargo:rustc-cfg=metal");
    }
    // Windows даёт главному потоку 1 МБ стека против 8 МБ на Mac и Linux: загрузке этого мало.
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }
    #[cfg(windows)]
    if var("CARGO_CFG_TARGET_OS") == "windows" {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/luch.ico").set("ProductName", "Последний луч").set("FileDescription", "Последний луч");
        if let Err(e) = r.compile() {
            println!("cargo:warning=игра соберётся без значка: {e}");
        }
    }
}
