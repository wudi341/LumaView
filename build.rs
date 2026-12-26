fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        println!("cargo:rerun-if-changed=packaging/windows/lumaview.rc");
        println!("cargo:rerun-if-changed=packaging/windows/lumaview.ico");
        if let Err(error) = embed_resource::compile(
            "packaging/windows/lumaview.rc",
            embed_resource::ParamsIncludeDirs(["packaging/windows"]),
        )
        .manifest_required()
        {
            panic!("Windows resource compiler failed: {error:?}");
        }
    }
}
