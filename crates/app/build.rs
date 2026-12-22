//! Info.plist внутри самой программы: и без бандла система знает имя игры и включает игровой режим.
fn main() {
    let plist = concat!(env!("CARGO_MANIFEST_DIR"), "/Info.plist");
    println!("cargo:rerun-if-changed={plist}");
    println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{plist}");
}
