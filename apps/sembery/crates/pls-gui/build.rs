fn main() {
    // Embed the Windows icon/version resource compiled from sembery-app-icon.ico.
    // The `.res` is prebuilt from the committed .ico so no Windows SDK is needed
    // at build time; it is only linked into MSVC Windows binaries.
    println!("cargo:rerun-if-changed=assets/sembery-app-icon.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo manifest dir");
        let resource = format!("{manifest_dir}/assets/sembery-app-icon.res");
        println!("cargo:rustc-link-arg-bins={resource}");
    }
}
