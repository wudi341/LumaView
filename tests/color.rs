use anyhow::Result;
use image::{
    ExtendedColorType, ImageEncoder, Rgb, RgbImage, Rgba, RgbaImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder, tiff::TiffEncoder, webp::WebPEncoder},
};
use lumaview::{
    decode::{self, Cancel, ColorStatus, Request},
    region::Region,
    transform::Transform,
};
use std::{fs, io::Cursor};

// Reference values from Little CMS 2.16, relative-colorimetric sRGB output.
// The generator and transicc invocation are in TESTING.md.
const P3: [[u8; 3]; 4] = [[192, 94, 40], [56, 200, 134], [57, 73, 200], [128; 3]];
const SRGB: [[u8; 3]; 4] = [[206, 87, 13], [0, 203, 128], [53, 74, 208], [128; 3]];

fn tagged(encoder: impl ImageEncoder, bytes: &[u8], profile: Vec<u8>) -> Result<()> {
    let mut encoder = encoder;
    encoder.set_icc_profile(profile)?;
    encoder.write_image(bytes, 512, 64, ExtendedColorType::Rgba8)?;
    Ok(())
}

#[test]
fn p3_to_srgb_matches_reference_and_preserves_straight_alpha() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let colors = RgbaImage::from_fn(512, 64, |x, y| {
        let [r, g, b] = P3[x as usize / 128];
        Rgba([r, g, b, (y * 4) as u8])
    });
    for ext in ["png", "webp", "tiff"] {
        let profile = moxcms::ColorProfile::new_display_p3().encode()?;
        let path = dir.path().join(format!("colors.{ext}"));
        let mut file = Cursor::new(Vec::new());
        match ext {
            "png" => tagged(PngEncoder::new(&mut file), &colors, profile)?,
            "webp" => tagged(WebPEncoder::new_lossless(&mut file), &colors, profile)?,
            _ => tagged(TiffEncoder::new(&mut file), &colors, profile)?,
        }
        fs::write(&path, file.get_ref())?;
        let image = decode::load(&path)?;
        assert_eq!(image.color, ColorStatus::IccToSrgb, "{ext}");
        let data = image.frames[0].buffer();
        for (i, reference) in SRGB.iter().enumerate() {
            for y in [1, 31, 32, 63] {
                let [b, g, r, a] = data.get_pixel(128 * i as u32 + 64, y).0;
                assert_eq!(a, (y * 4) as u8, "{ext} alpha");
                for (actual, &target) in [r, g, b].iter().zip(reference) {
                    assert!(
                        actual.abs_diff(target) <= 2,
                        "{ext} {:?} vs {reference:?}",
                        [r, g, b]
                    );
                }
            }
        }
        assert_eq!(fs::read(path)?, file.into_inner());
    }
    Ok(())
}

#[test]
fn jpeg_crop_and_preview_use_same_profile_as_the_full_buffer() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("color.jpg");
    let pixels = RgbImage::from_fn(640, 320, |x, _| Rgb(P3[x as usize / 160]));
    let mut encoder = JpegEncoder::new_with_quality(fs::File::create(&path)?, 97);
    encoder.set_icc_profile(moxcms::ColorProfile::new_display_p3().encode()?)?;
    encoder.encode_image(&pixels)?;
    drop(encoder);
    let full = decode::load(&path)?;
    let preview = decode::load_for(
        &path,
        &Request {
            edge: 160,
            ..Default::default()
        },
    )?;
    let rect = Region {
        x: 40,
        y: 50,
        width: 560,
        height: 81,
    };
    let crop = decode::read_region(&path, rect, Transform::default(), &Cancel::default())?;
    assert_eq!(full.color, ColorStatus::IccToSrgb);
    assert_eq!(preview.color, ColorStatus::IccToSrgb);
    for i in 0..4 {
        let x = 80 + i * 160;
        let original = full.frames[0].buffer().get_pixel(x, 64);
        assert_eq!(original, crop.buffer().get_pixel(x - rect.x, 64 - rect.y));
        let small = preview.frames[0].buffer().get_pixel(x / 4, 16);
        assert_eq!(original, small);
    }
    Ok(())
}

#[test]
fn unsupported_icc_is_identified_without_destroying_pixels() -> Result<()> {
    let dir = tempfile::tempdir()?;
    for metadata in [vec![1; 512], vec![0; 1024 * 1024 + 1]] {
        let path = dir.path().join("invalid.png");
        let color = RgbaImage::from_pixel(512, 64, Rgba([99, 88, 77, 66]));
        tagged(PngEncoder::new(fs::File::create(&path)?), &color, metadata)?;
        let image = decode::load(&path)?;
        assert_eq!(image.color, ColorStatus::UnappliedIcc);
        assert_eq!(image.frames[0].buffer().get_pixel(2, 3).0, [77, 88, 99, 66]);
    }
    Ok(())
}
