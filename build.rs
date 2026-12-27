fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        use std::{env, fs, path::PathBuf};
        println!("cargo:rerun-if-changed=Cargo.toml");
        println!("cargo:rerun-if-changed=packaging/windows/lumaview.rc");
        println!("cargo:rerun-if-changed=packaging/windows/lumaview.ico");
        // embed-resource adds OUT_DIR to the resource compiler's include path.
        let out = PathBuf::from(env::var("OUT_DIR")?);
        fs::write(
            out.join("lumaview-version.h"),
            format!(
                "#define LV_VERSION {},{},{},0\n#define LV_VERSION_STRING \"{}\"\n#define LV_FILE_FLAGS {}\n",
                env!("CARGO_PKG_VERSION_MAJOR"),
                env!("CARGO_PKG_VERSION_MINOR"),
                env!("CARGO_PKG_VERSION_PATCH"),
                env!("CARGO_PKG_VERSION"),
                if env!("CARGO_PKG_VERSION_PRE").is_empty() {
                    "0x0L"
                } else {
                    "0x2L" // VS_FF_PRERELEASE
                },
            ),
        )?;
        embed_resource::compile(
            "packaging/windows/lumaview.rc",
            embed_resource::ParamsIncludeDirs(["packaging/windows"]),
        )
        .manifest_required()?;
    }
    Ok(())
}
