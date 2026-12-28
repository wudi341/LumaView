//! Real strip boundaries, including the shorter final strip and EXIF axis swaps.
use anyhow::{Context, Result};
use image::{Rgb, RgbImage, imageops, metadata::Orientation};
use lumaview::{
    decode::{self, Cancel, ColorStatus, Request, Scaling},
    region::Region,
    transform::Transform,
};
use std::{fs, io::Cursor};
use tiff::{
    encoder::{Compression, TiffEncoder, colortype},
    tags::Tag,
};

fn encode(
    pixels: &RgbImage,
    tag: u16,
    compression: Compression,
    rows: u32,
    p3: bool,
) -> Result<Vec<u8>> {
    let mut data = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut data)?.with_compression(compression);
    let mut image = encoder.new_image::<colortype::RGB8>(pixels.width(), pixels.height())?;
    image.rows_per_strip(rows)?;
    image.encoder().write_tag(Tag::Orientation, tag)?;
    if p3 {
        let icc = moxcms::ColorProfile::new_display_p3().encode()?;
        image.encoder().write_tag(Tag::IccProfile, icc.as_slice())?;
    }
    image.write_data(pixels)?;
    Ok(data.into_inner())
}

fn pattern() -> RgbImage {
    RgbImage::from_fn(4099, 53, |x, y| {
        Rgb([(x * 31 + y) as u8, (x + 3 * y) as u8, (x * y) as u8])
    })
}

#[test]
fn strip_previews_match_png_coverage_and_all_eight_orientations() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let png = dir.path().join("control.png");
    let tiff = dir.path().join("photo.tif");
    let pixels = pattern();
    pixels.save(&png)?;
    let reference = decode::load_for(&png, &Request::fit([493, 21]))?;
    let upright = reference.frames[0].buffer();
    assert_eq!(upright.dimensions(), (493, 6));
    for tag in 1..=8 {
        let op = Transform::from(Orientation::from_exif(tag).context("orientation")?);
        let original = encode(&pixels, u16::from(tag), Compression::Uncompressed, 7, false)?;
        fs::write(&tiff, &original)?;
        let (w, h) = op.dimensions((493, 21));
        let photo = decode::load_for(&tiff, &Request::fit([w, h]))?;
        assert_eq!(photo.scaling, Scaling::Regions);
        assert_eq!(photo.dimensions, op.dimensions(pixels.dimensions()));
        let expected = op
            .apply(upright, upright.width(), upright.height())
            .context("apply EXIF")?;
        assert!(photo.frames[0].buffer() == &expected, "orientation {tag}");
        assert_eq!(original, fs::read(&tiff)?);
    }
    Ok(())
}

#[test]
fn clipped_strips_match_source_pixels_after_exif_and_user_transforms() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("rotated.tiff");
    let pixels = pattern();
    let mut expected = imageops::rotate90(&pixels);
    for p in expected.pixels_mut() {
        p.0.swap(0, 2);
    }
    let upright = image::DynamicImage::ImageRgb8(expected).into_rgba8();
    for compression in [
        Compression::Uncompressed,
        Compression::Packbits,
        Compression::Lzw,
        Compression::Deflate(Default::default()),
    ] {
        let bytes = encode(&pixels, 6, compression, 7, false)?;
        fs::write(&path, &bytes)?;
        let full = decode::load(&path)?;
        assert_eq!(full.scaling, Scaling::Regions);
        assert!(full.frames[0].buffer() == &upright);
        for tag in 1..=8 {
            let op = Transform::from(Orientation::from_exif(tag).context("orientation")?);
            let display = op
                .apply(&upright, upright.width(), upright.height())
                .context("apply user transform")?;
            for (x, y) in [
                (0, 0),
                (13, 31),
                (display.width() - 17, display.height() - 19),
            ] {
                let area = Region {
                    x,
                    y,
                    width: 17,
                    height: 19,
                };
                let expected = imageops::crop_imm(&display, x, y, 17, 19).to_image();
                let cropped = decode::read_region(&path, area, op, &Cancel::default())?;
                assert!(
                    cropped.buffer() == &expected,
                    "operation {tag}, x={x}, y={y}"
                );
            }
        }
        assert_eq!(bytes, fs::read(&path)?);
    }
    Ok(())
}

#[test]
fn profile_budget_and_cancellation_apply_to_the_strip_path() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("p3.tif");
    let pixels = RgbImage::from_pixel(4096, 64, Rgb([192, 94, 40]));
    let bytes = encode(&pixels, 1, Compression::Uncompressed, 8, true)?;
    fs::write(&path, &bytes)?;
    let mut request = Request::fit([512, 32]);
    request.preload_budget = Some(512 * 8 * 4 - 1);
    assert!(decode::load_for(&path, &request).is_err());
    request.preload_budget = Some(512 * 8 * 4);
    let preview = decode::load_for(&path, &request)?;
    assert_eq!(preview.scaling, Scaling::Regions);
    assert_eq!(preview.color, ColorStatus::IccToSrgb);
    assert_eq!(preview.frames[0].buffer().dimensions(), (512, 8));
    let area = Region {
        x: 829,
        y: 51,
        width: 9,
        height: 11,
    };
    let native = decode::read_region(&path, area, Transform::default(), &request.cancel)?;
    for frame in [&preview.frames[0], &native] {
        let color = frame.buffer().get_pixel(2, 4).0;
        for (actual, expected) in color.into_iter().zip([13, 87, 206, 255]) {
            assert!(actual.abs_diff(expected) <= 1);
        }
    }
    let outside = Region {
        y: u32::MAX,
        ..area
    };
    assert!(decode::read_region(&path, outside, Transform::default(), &request.cancel).is_err());
    request.cancel.cancel();
    assert!(decode::read_region(&path, area, Transform::default(), &request.cancel).is_err());
    assert!(decode::load_for(&path, &request).is_err());
    fs::write(&path, &bytes[..bytes.len() / 2])?;
    assert!(decode::load(&path).is_err());
    Ok(())
}

#[test]
fn large_single_strips_and_small_images_use_the_general_decoder() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("fallback.tif");
    for (w, h) in [(97, 61), (4096, 384)] {
        let pixels = RgbImage::from_pixel(w, h, Rgb([22, 15, 91]));
        let bytes = encode(&pixels, 1, Compression::Uncompressed, h, false)?;
        fs::write(&path, &bytes)?;
        let decoded = decode::load_for(&path, &Request::fit([100, 80]))?;
        assert_eq!(decoded.scaling, Scaling::Raster);
        assert_eq!(
            decoded.frames[0].buffer().get_pixel(2, 4).0,
            [91, 15, 22, 255]
        );
    }
    Ok(())
}

#[test]
fn default_single_strip_and_oversized_profile_are_bounded() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("default-rows.tiff");
    let pixels = RgbImage::from_pixel(4096, 9, Rgb([5, 92, 173]));
    let mut data = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut data)?;
    let mut image = encoder.new_image::<colortype::RGB8>(pixels.width(), pixels.height())?;
    image.rows_per_strip(u32::MAX)?;
    image
        .encoder()
        .write_tag(Tag::IccProfile, vec![0u8; 1024 * 1024 + 1].as_slice())?;
    image.write_data(&pixels)?;
    fs::write(&path, data.into_inner())?;
    let photo = decode::load_for(&path, &Request::fit([1024, 680]))?;
    assert_eq!(photo.scaling, Scaling::Regions);
    assert_eq!(photo.color, ColorStatus::UnappliedIcc);
    assert_eq!(
        photo.frames[0].buffer().get_pixel(0, 0).0,
        [173, 92, 5, 255]
    );
    Ok(())
}

#[test]
fn high_depth_large_strips_do_not_lose_precision_before_resizing() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("deep.tiff");
    let pixels = image::ImageBuffer::from_fn(4097, 9, |x, y| {
        Rgb([(x * y) as u16, (x * 909) as u16, (x + y * 128) as u16])
    });
    pixels.save(&path)?;
    let photo = decode::load_for(&path, &Request::fit([513, 40]))?;
    assert_eq!(photo.scaling, Scaling::Raster);
    let mut reference = image::DynamicImage::ImageRgb16(pixels)
        .thumbnail(513, 513)
        .into_rgba8();
    for pixel in reference.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    assert!(photo.frames[0].buffer() == &reference);
    Ok(())
}

#[test]
fn native_u16_samples_cross_strips_without_byte_swaps() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("ramp.tif");
    let pixels = image::ImageBuffer::from_fn(4097, 37, |x, y| {
        Rgb([
            (x * 253 + y) as u16,
            (x + 43 * y) as u16,
            (32769 + x * 7) as u16,
        ])
    });
    let mut file = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut file)?;
    let mut strips = encoder.new_image::<colortype::RGB16>(pixels.width(), pixels.height())?;
    strips.rows_per_strip(8)?;
    strips.write_data(&pixels)?;
    fs::write(&path, file.into_inner())?;
    let mut expected = image::DynamicImage::ImageRgb16(pixels).into_rgba8();
    for px in expected.pixels_mut() {
        px.0.swap(0, 2);
    }
    let full = decode::load(&path)?;
    assert_eq!(full.scaling, Scaling::Regions);
    assert!(full.frames[0].buffer() == &expected);
    let crop = Region {
        x: 4020,
        y: 30,
        width: 77,
        height: 7,
    };
    let last = decode::read_region(&path, crop, Transform::default(), &Cancel::default())?;
    assert!(last.buffer() == &imageops::crop_imm(&expected, 4020, 30, 77, 7).to_image());
    Ok(())
}
