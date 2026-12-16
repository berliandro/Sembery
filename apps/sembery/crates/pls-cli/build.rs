fn main() {
    // Share the Sembery app icon resource with the CLI binary on Windows builds.
    println!("cargo:rerun-if-changed=../pls-gui/assets/sembery-app-icon.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo manifest dir");
        let resource = format!("{manifest_dir}/../pls-gui/assets/sembery-app-icon.res");
        println!("cargo:rustc-link-arg-bins={resource}");
    }
}
