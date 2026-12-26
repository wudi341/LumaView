//! Rebuild all application icon sizes from the original SVG, including a
//! native multi-image ICO. The packaging scripts use the same source.
use anyhow::{Context, Result};
use image::{
    ExtendedColorType,
    codecs::ico::{IcoEncoder, IcoFrame},
};
use std::{
    fs::{self, File},
    path::PathBuf,
};

fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .context("Supply output directory")?,
    );
    fs::create_dir_all(&dir)?;
    let art = include_str!("../assets/lumaview.svg");
    let mut frames = Vec::new();
    for edge in [16, 24, 32, 48, 64, 128, 192, 256, 512, 1024] {
        // Supersample small sizes so the ridges remain smooth on 1x displays.
        let (mut bitmap, _) = lumaview::decode::render_vector(art, edge.max(256))?;
        if bitmap.width() != edge {
            bitmap =
                image::imageops::resize(&bitmap, edge, edge, image::imageops::FilterType::Lanczos3);
        }
        bitmap.save(dir.join(format!("lumaview-{edge}.png")))?;
        if edge <= 256 {
            frames.push(IcoFrame::as_png(
                &bitmap,
                edge,
                edge,
                ExtendedColorType::Rgba8,
            )?);
        }
    }
    IcoEncoder::new(File::create(dir.join("lumaview.ico"))?).encode_images(&frames)?;
    Ok(())
}
