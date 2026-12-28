//! Small real TIFF directories with independently compressed and padded tiles.
use anyhow::Result;
use image::{Rgb, RgbImage, imageops};
use lumaview::{
    decode::{self, Cancel, Request, Scaling},
    region::Region,
    transform::Transform,
};
use std::{fs, io::Cursor};
use tiff::{
    encoder::{
        TiffEncoder,
        compression::{CompressionAlgorithm, Lzw},
    },
    tags::Tag,
};

#[test]
fn independent_lzw_edge_with_a_horizontal_predictor_and_orientation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("edge.tiff");
    let original = include_bytes!("fixtures/rgb/tiled-16.tiff");
    fs::write(&path, original)?;
    let full = decode::load(&path)?;
    assert_eq!(full.dimensions, (128, 208));
    assert_eq!(full.scaling, Scaling::Regions);
    // EXIF 6 moves the orange strip to the top. The last 64 rows come
    // from the valid part of a 144-pixel tile. Padding must stay hidden.
    for (_, y, px) in full.frames[0].buffer().enumerate_pixels() {
        let expected = if y < 48 {
            [40, 94, 191, 255]
        } else {
            [134, 200, 56, 255]
        };
        assert_eq!(px.0, expected, "display row {y}");
    }
    let fit = decode::load_for(&path, &Request::fit([32, 52]))?;
    assert_eq!(fit.frames[0].buffer().dimensions(), (32, 52));
    for (x, y, px) in fit.frames[0].buffer().enumerate_pixels() {
        assert_eq!(px, full.frames[0].buffer().get_pixel(x * 4, y * 4));
    }
    let edge = Region {
        x: 118,
        y: 136,
        width: 10,
        height: 72,
    };
    let patch = decode::read_region(&path, edge, Transform::default(), &Cancel::default())?;
    assert!(
        patch
            .buffer()
            .pixels()
            .all(|px| px.0 == [134, 200, 56, 255])
    );
    assert_eq!(&fs::read(&path)?[..], original);
    Ok(())
}

fn pattern(w: u32, h: u32) -> RgbImage {
    RgbImage::from_fn(w, h, |x, y| {
        Rgb([
            ((x * 35 + y) % 251) as u8,
            ((y * 19 + x) % 233) as u8,
            ((x + 17 * y) % 199) as u8,
        ])
    })
}

/// Repeat each 8-bit value in both bytes for RGB16. Use padding bytes
/// that must never appear on the bottom or right edges.
fn tiled(rgb: &RgbImage, depth: u16, orient: u16) -> Result<Vec<u8>> {
    const TILE: u32 = 128;
    let mut bytes = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut bytes)?;
    let mut dir = encoder.image_directory()?;
    dir.write_tag(Tag::ImageWidth, rgb.width())?;
    dir.write_tag(Tag::ImageLength, rgb.height())?;
    dir.write_tag(Tag::Orientation, orient)?;
    dir.write_tag(Tag::BitsPerSample, &[depth; 3][..])?;
    dir.write_tag(Tag::SamplesPerPixel, 3u16)?;
    dir.write_tag(Tag::Compression, 5u16)?;
    dir.write_tag(Tag::PhotometricInterpretation, 2u16)?;
    dir.write_tag(Tag::TileWidth, TILE)?;
    dir.write_tag(Tag::TileLength, TILE)?;
    let mut offsets = Vec::new();
    let mut lengths = Vec::new();
    for row in 0..rgb.height().div_ceil(TILE) {
        for col in 0..rgb.width().div_ceil(TILE) {
            let mut block = Vec::new();
            for y in 0..TILE {
                for x in 0..TILE {
                    let pixel = rgb
                        .get_pixel_checked(col * TILE + x, row * TILE + y)
                        .copied()
                        .unwrap_or(Rgb([255; 3]));
                    for value in pixel.0 {
                        block.push(value);
                        if depth == 16 {
                            block.push(value);
                        }
                    }
                }
            }
            let mut compressed = Vec::new();
            Lzw.write_to(&mut compressed, &block)?;
            offsets.push(u32::try_from(dir.write_data(compressed.as_slice())?)?);
            lengths.push(u32::try_from(compressed.len())?);
        }
    }
    dir.write_tag(Tag::TileOffsets, offsets.as_slice())?;
    dir.write_tag(Tag::TileByteCounts, lengths.as_slice())?;
    dir.finish()?;
    Ok(bytes.into_inner())
}

#[test]
fn tiled_rgb_matches_upright_png_at_fit_and_across_tile_edges() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("tiles.tif");
    let control = dir.path().join("source.png");
    let source = pattern(3193, 279);
    source.save(&control)?;
    let upright = decode::load(&control)?;
    let fit = decode::load_for(&control, &Request::fit([439, 181]))?;
    for (depth, tag) in [(8, 1), (16, 6)] {
        let original = tiled(&source, depth, tag)?;
        fs::write(&path, &original)?;
        let viewport = if tag == 1 { [439, 181] } else { [181, 439] };
        let preview = decode::load_for(&path, &Request::fit(viewport))?;
        assert_eq!(preview.scaling, Scaling::Regions);
        let oriented = |frame: &image::Frame| {
            if tag == 1 {
                frame.buffer().clone()
            } else {
                imageops::rotate90(frame.buffer())
            }
        };
        assert!(preview.frames[0].buffer() == &oriented(&fit.frames[0]));
        let native = oriented(&upright.frames[0]);
        assert_eq!(preview.dimensions, native.dimensions());
        assert!(decode::load(&path)?.frames[0].buffer() == &native);
        for (x, y) in [
            (0, 0),
            (121, 124),
            (native.width() - 29, native.height() - 33),
        ] {
            let crop = Region {
                x,
                y,
                width: 29,
                height: 33,
            };
            let expected = imageops::crop_imm(&native, x, y, 29, 33).to_image();
            let got = decode::read_region(&path, crop, Transform::default(), &Cancel::default())?;
            assert!(got.buffer() == &expected, "{depth} bit at {x}, {y}");
        }
        assert_eq!(fs::read(&path)?, original);
    }
    Ok(())
}

#[test]
fn tile_decode_honors_cancellation_and_projection_limits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("small.tiff");
    let original = tiled(&pattern(199, 175), 16, 1)?;
    fs::write(&path, &original)?;
    let mut request = Request::fit([96, 96]);
    request.preload_budget = Some(1);
    assert!(decode::load_for(&path, &request).is_err());
    request.preload_budget = Some(96 * 96 * 4);
    assert_eq!(decode::load_for(&path, &request)?.scaling, Scaling::Regions);
    request.cancel.cancel();
    assert!(decode::load_for(&path, &request).is_err());
    fs::write(&path, &original[..original.len() / 2])?;
    assert!(decode::load(&path).is_err());
    Ok(())
}

#[test]
fn one_padded_tile_preserves_sensor_values_at_sixteen_bits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("partial.tiff");
    let pixels = pattern(63, 115);
    fs::write(&path, tiled(&pixels, 16, 1)?)?;
    let decoded = decode::load(&path)?;
    assert_eq!(decoded.scaling, Scaling::Regions);
    for (pixel, result) in pixels.pixels().zip(decoded.frames[0].buffer().pixels()) {
        let [r, g, b] = pixel.0;
        assert_eq!(result.0, [b, g, r, 255]);
    }
    Ok(())
}
