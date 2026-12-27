// `coreaudio`: on a Mac the output goes straight through CoreAudio, on other systems through cpal.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(coreaudio)");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "macos") && std::env::var_os("CARGO_FEATURE_PORTABLE").is_none() {
        println!("cargo:rustc-cfg=coreaudio");
    }
}
