//! Puts the game's icon in the program file, for Explorer and shortcuts.
//!
//! `icon/soulink.res` is made ahead, so that a build needs no resource
//! compiler: after changing the icon, run in `icon/`
//! `rc.exe /fo soulink.res soulink.rc`.

fn main() {
    let icon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../icon/soulink.res");
    println!("cargo::rerun-if-changed={icon}");
    // Only Microsoft's linker takes a .res file as it is.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc") {
        println!("cargo::rustc-link-arg-bins={icon}");
    }
}
