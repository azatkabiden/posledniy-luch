// `coreaudio`: на Mac вывод идёт напрямую через CoreAudio, на остальных системах через cpal.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(coreaudio)");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "macos") && std::env::var_os("CARGO_FEATURE_PORTABLE").is_none() {
        println!("cargo:rustc-cfg=coreaudio");
    }
}
