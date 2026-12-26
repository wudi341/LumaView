//! Generate a private set of known Display P3 patches. Compare with Little CMS
//! independently of LumaView. Requires a new output directory.
use anyhow::{Context, Result};
use image::{
    ImageEncoder, Rgb, RgbImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
};
use std::{fs, path::PathBuf};

fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .context("Pass a new output directory")?,
    );
    fs::create_dir(&dir)?;
    let profile = moxcms::ColorProfile::new_display_p3().encode()?;
    fs::write(dir.join("p3.icc"), &profile)?;
    let colors = [[192, 94, 40], [56, 200, 134], [57, 73, 200], [128; 3]];
    for [r, g, b] in colors {
        println!("{r} {g} {b}");
    }
    let chart = |width| {
        RgbImage::from_fn(width, width / 2, |x, _| {
            Rgb(colors[(x * 4 / width) as usize])
        })
    };
    let file = fs::File::create_new(dir.join("p3.png"))?;
    let mut png = PngEncoder::new(file);
    png.set_icc_profile(profile.clone())?;
    let pixels = chart(640);
    png.write_image(
        &pixels,
        pixels.width(),
        pixels.height(),
        image::ExtendedColorType::Rgb8,
    )?;
    let file = std::io::BufWriter::new(fs::File::create_new(dir.join("p3.jpg"))?);
    let mut jpeg = JpegEncoder::new_with_quality(file, 97);
    jpeg.set_icc_profile(profile)?;
    jpeg.encode_image(&chart(4096))?;
    // The center stays translucent. A separate stripe resolves only in
    // the original crop, providing a reliable signal for a screen test.
    let alpha = image::RgbaImage::from_fn(4096, 512, |x, _| {
        if (2304..2432).contains(&x) {
            let value = if x.is_multiple_of(2) { 25 } else { 230 };
            image::Rgba([value, value, value, 255])
        } else {
            image::Rgba([240, 80, 40, 128])
        }
    });
    alpha.save(dir.join("alpha.png"))?;
    Ok(())
}
