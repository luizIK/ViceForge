//! The launcher's icon (`assets/clancy.ico`, the brand kit's) in its executable, for Explorer,
//! shortcuts and the taskbar: `assets/clancy-icon.res`, a resource file made from the icon's
//! images (a test, `iconres`, checks it is the icon's), handed to the linker, which takes `.res`
//! files as they are. Kept made rather than made here, so that this script only names a file.

fn main() {
    println!("cargo:rerun-if-changed=assets/clancy-icon.res");
    println!("cargo:rerun-if-changed=../../VERSION");
    println!("cargo:rerun-if-env-changed=CLANCY_RELEASE_VERSION");

    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let version = std::env::var("CLANCY_RELEASE_VERSION")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            std::fs::read_to_string(std::path::Path::new(&dir).join("../../VERSION"))
                .ok()
                .and_then(|s| s.lines().next().map(|l| l.trim().to_owned()))
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
    println!("cargo:rustc-env=VICEFORGE_VERSION={version}");

    let windows_msvc = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if windows_msvc {
        println!("cargo:rustc-link-arg-bins={dir}\\assets\\clancy-icon.res");
    }
}
