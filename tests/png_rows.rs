use anyhow::Result;
use image::{ExtendedColorType, ImageEncoder, Rgba, RgbaImage, codecs::png::PngEncoder, imageops};
use lumaview::{
    decode::{self, Cancel, Request, Scaling},
    region::Region,
    transform::Transform,
};
use std::fs;

#[test]
fn row_preview_weights_coverage_and_excludes_hidden_colors() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("alpha.png");
    let pixels = RgbaImage::from_fn(4096, 48, |x, y| {
        if (x + y) % 2 == 0 {
            Rgba([220, 18, 50, 255])
        } else {
            Rgba([0, 255, 255, 0])
        }
    });
    pixels.save(&path)?;
    let full = decode::load(&path)?;
    assert_eq!(full.scaling, Scaling::Regions);
    assert_eq!(full.frames[0].buffer().get_pixel(1, 0).0, [255, 255, 0, 0]);
    for edge in [1, 64, 1024, 2048] {
        let preview = decode::load_for(
            &path,
            &Request {
                edge,
                ..Default::default()
            },
        )?;
        assert_eq!(preview.dimensions, (4096, 48));
        assert_eq!(preview.frames[0].buffer().width(), edge);
        assert!(
            preview.frames[0]
                .buffer()
                .pixels()
                .all(|pixel| pixel.0 == [50, 18, 220, 128])
        );
    }
    Ok(())
}

#[test]
fn streaming_crop_matches_full_exif_and_display_transformations() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("oriented.png");
    let pixels = RgbaImage::from_fn(3101, 97, |x, y| Rgba([x as u8, y as u8, 37, (x + y) as u8]));
    let mut encoder = PngEncoder::new(fs::File::create(&path)?);
    encoder.set_exif_metadata(vec![
        73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
    ])?;
    encoder.write_image(&pixels, 3101, 97, ExtendedColorType::Rgba8)?;
    let full = decode::load(&path)?;
    assert_eq!(full.dimensions, (97, 3101));
    let original = full.frames[0].buffer();
    assert_eq!(original.dimensions(), full.dimensions);
    let area = Region {
        x: 12,
        y: 19,
        width: 57,
        height: 63,
    };
    for n in 1..=8 {
        let exif = image::metadata::Orientation::from_exif(n).expect("valid orientation");
        let op = Transform::from(exif);
        let reference = op.apply(original, 97, 3101).expect("complete pixels");
        let expected =
            imageops::crop_imm(&reference, area.x, area.y, area.width, area.height).to_image();
        let actual = decode::read_region(&path, area, op, &Cancel::default())?;
        assert_eq!(actual.buffer().as_raw().len(), expected.as_raw().len());
        assert!(actual.buffer() == &expected, "orientation {n}");
    }
    let outside = Region {
        x: u32::MAX,
        ..area
    };
    assert!(decode::read_region(&path, outside, Transform::default(), &Cancel::default()).is_err());
    let short = fs::read(&path)?;
    fs::write(&path, &short[..short.len() / 2])?;
    assert!(decode::load(&path).is_err());
    Ok(())
}

#[test]
fn indexed_png_and_odd_sizes_use_correct_color_and_alpha() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("palette.png");
    let (w, h) = (4103u32, 17u32);
    let mut png = png::Encoder::new(fs::File::create(&path)?, w, h);
    png.set_color(png::ColorType::Indexed);
    png.set_depth(png::BitDepth::Eight);
    png.set_palette([80, 120, 160, 225, 210, 4].as_slice());
    png.set_trns([203, 0].as_slice());
    let mut writer = png.write_header()?;
    writer.write_image_data(&vec![0; (w * h) as usize])?;
    writer.finish()?;
    for edge in [1, 113, 1064, 4000, 5000] {
        let image = decode::load_for(
            &path,
            &Request {
                edge,
                ..Default::default()
            },
        )?;
        assert_eq!(image.scaling, Scaling::Regions);
        assert_eq!(image.frames[0].buffer().width(), edge.min(w));
        assert!(
            image.frames[0]
                .buffer()
                .pixels()
                .all(|pixel| pixel.0 == [160, 120, 80, 203])
        );
    }
    Ok(())
}

#[test]
fn large_animated_png_stays_on_the_animation_path() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("wide.apng");
    let mut encoder = png::Encoder::new(fs::File::create(&path)?, 4096, 5);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(2, 0)?;
    let mut writer = encoder.write_header()?;
    for v in [20, 220] {
        writer.write_image_data(&vec![v; 4096 * 5])?;
    }
    writer.finish()?;
    let anim = decode::load(&path)?;
    assert_eq!(anim.frames.len(), 2);
    assert_eq!(anim.scaling, Scaling::Raster);
    assert_eq!(
        anim.frames[1].buffer().get_pixel(3100, 4).0,
        [220, 220, 220, 255]
    );
    Ok(())
}

#[test]
fn sixteen_bit_samples_use_both_bytes_before_rounding() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("gray-alpha-16.png");
    let image = image::ImageBuffer::from_fn(4097, 3, |x, y| {
        image::LumaA([
            ((x * 47 + y * 139) % 65536) as u16,
            ((x * 127 + y * 307) % 65536) as u16,
        ])
    });
    image.save(&path)?;
    let reference = image::open(&path)?.into_rgba8();
    let decoded = decode::load(&path)?;
    assert_eq!(decoded.scaling, Scaling::Regions);
    assert!(decoded.frames[0].buffer() == &reference);
    let region = Region {
        x: 2100,
        y: 1,
        width: 95,
        height: 2,
    };
    let frame = decode::read_region(&path, region, Transform::default(), &Cancel::default())?;
    assert!(frame.buffer() == &imageops::crop_imm(&reference, 2100, 1, 95, 2).to_image());
    Ok(())
}
