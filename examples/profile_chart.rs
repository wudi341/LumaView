//! Generate a private set of known Display P3 patches. Compare with Little CMS
//! independently of LumaView. Requires a new output directory.
use anyhow::{Context, Result, ensure};
use image::{
    ImageEncoder, Rgb, RgbImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
};
use std::{fs, path::PathBuf};

fn chart_profile() -> Result<Vec<u8>> {
    let mut profile = moxcms::ColorProfile::new_display_p3().encode()?;
    // moxcms 0.8.2 always writes the wall clock, even if the profile has an
    // explicit date. Normalize the ICC dateTimeNumber for these fixtures only.
    // A future writer with a profile ID must not leave an invalid ID behind.
    ensure!(
        profile.len() >= 128 && &profile[36..40] == b"acsp" && profile[84..100] == [0; 16],
        "Unexpected ICC header in the generated Display P3 profile"
    );
    let date = [2026u16, 12, 27, 0, 0, 0].map(u16::to_be_bytes);
    profile[24..36].copy_from_slice(date.as_flattened());
    Ok(profile)
}

fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .context("Pass a new output directory")?,
    );
    fs::create_dir(&dir)?;
    let profile = chart_profile()?;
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

#[test]
fn chart_uses_a_fixed_valid_icc_timestamp() -> Result<()> {
    let encoded = chart_profile()?;
    let profile = moxcms::ColorProfile::new_from_slice(&encoded)?;
    assert_eq!(
        profile.creation_date_time,
        moxcms::ColorDateTime {
            year: 2026,
            month: 12,
            day_of_the_month: 27,
            hours: 0,
            minutes: 0,
            seconds: 0,
        }
    );
    assert_eq!(encoded, chart_profile()?);
    Ok(())
}
