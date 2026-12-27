use image::{Delay, DynamicImage, Frame, ImageFormat, Rgba, RgbaImage, codecs::gif::GifEncoder};
use lumaview::{catalog::Catalog, decode};
use std::{fs, io::Write, path::Path};

#[test]
fn jpeg_aliases_are_sorted_and_decoded_in_folders() -> anyhow::Result<()> {
    use lumaview::catalog::{is_candidate, jpeg_path};
    let temp = tempfile::tempdir()?;
    let jpeg = include_bytes!("fixtures/jpeg/progressive.jpg");
    let names = ["photo1.JpE", "photo2.JFIF", "photo3.jpg", "photo10.JPEG"];
    for name in names.iter().rev() {
        fs::write(temp.path().join(name), jpeg)?;
    }
    let list = Catalog::scan(temp.path(), None, |_| true)?;
    assert_eq!(list.len(), names.len());
    for (n, name) in names.iter().enumerate() {
        let path = temp.path().join(name);
        assert_eq!(list.at(n), Some(path.as_path()));
        assert!(jpeg_path(&path));
        assert_eq!(decode::load(&path)?.dimensions, (65, 49));
    }
    for suffix in [
        "png", "WEBP", "gif", "tiff", "TIF", "bmp", "ico", "avif", "svg", "apng",
    ] {
        let path = temp.path().join(format!("test.{suffix}"));
        assert!(is_candidate(&path) && !jpeg_path(&path), "{suffix}");
    }
    for name in ["photo.HeIC", "photo.heif"] {
        assert_eq!(
            is_candidate(&temp.path().join(name)),
            cfg!(feature = "heic")
        );
    }
    for name in ["pic.jpg.tmp", "pic", "pic.pdf", "x.notjpg", "abc.tga"] {
        assert!(!is_candidate(&temp.path().join(name)));
    }
    Ok(())
}

#[test]
fn reads_all_core_codecs_without_writing_to_sources() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let raster = RgbaImage::from_fn(32, 16, |x, y| Rgba([x as u8, y as u8, 82, 255]));
    for (format, ext) in [
        (ImageFormat::Jpeg, "JPG"),
        (ImageFormat::Png, "png"),
        (ImageFormat::WebP, "webp"),
        (ImageFormat::Bmp, "bmp"),
        (ImageFormat::Gif, "gif"),
        (ImageFormat::Tiff, "tiff"),
        (ImageFormat::Ico, "ico"),
    ] {
        let path = temp.path().join(format!("测试.{}", ext));
        let photo = DynamicImage::ImageRgba8(raster.clone());
        if format == ImageFormat::Jpeg {
            photo.to_rgb8().save(&path)?;
        } else {
            photo.save(&path)?;
        }
        let original = fs::read(&path)?;
        let decoded = decode::load(&path)?;
        assert_eq!(decoded.format, decode::Format::Raster(format));
        assert_eq!(decoded.dimensions, (32, 16));
        assert_eq!(decoded.frames.len(), 1);
        assert_eq!(fs::read(&path)?, original);
    }
    assert_eq!(Catalog::scan(temp.path(), None, |_| true)?.len(), 7);
    Ok(())
}

#[test]
fn animation_preserves_delays_and_distinct_frames() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("motion.gif");
    {
        let mut writer = GifEncoder::new(fs::File::create(&path)?);
        for i in 1..=3 {
            let pixels = RgbaImage::from_pixel(8, 4, Rgba([i * 70, 24, 10, 255]));
            writer.encode_frame(Frame::from_parts(
                pixels,
                0,
                0,
                Delay::from_numer_denom_ms(i as u32 * 50, 1),
            ))?;
        }
    }
    let decoded = decode::load(&path)?;
    assert_eq!(decoded.frames.len(), 3);
    // Only two frames fit. A truncated animation must never reach the LRU.
    let budget = decode::Request {
        preload_budget: Some(8 * 4 * 4 * 2),
        ..Default::default()
    };
    assert!(decode::load_for(&path, &budget).is_err());
    let thumb = decode::load_for(
        &path,
        &decode::Request {
            first_frame: true,
            ..Default::default()
        },
    )?;
    assert_eq!(thumb.frames.len(), 1);
    assert_eq!(thumb.frames[0].buffer(), decoded.frames[0].buffer());
    assert_eq!(decoded.frames[1].delay().numer_denom_ms(), (100, 1));
    assert_eq!(
        decoded.frames[2].buffer().get_pixel(0, 0).0,
        [10, 24, 210, 255]
    );
    Ok(())
}

#[test]
fn directory_selection_skips_nested_and_unrelated_files() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    fs::create_dir(dir.path().join("folder.jpg"))?;
    for file in ["photo10.png", "photo2.JPG", "photo1.png", "notes.txt"] {
        fs::write(dir.path().join(file), b"")?;
    }
    let selected = dir.path().join("photo2.JPG");
    let c = Catalog::scan(dir.path(), Some(&selected), |_| true)?;
    assert_eq!(c.current(), Some(selected.as_path()));
    assert_eq!(c.len(), 3);
    assert_eq!(c.index(), 1);
    assert_eq!(
        c.at(2).and_then(Path::file_name),
        Some("photo10.png".as_ref())
    );
    assert!(Catalog::scan(dir.path(), None, |_| false).is_err());
    Ok(())
}

#[test]
fn rejects_oversized_sparse_file_and_huge_gif_header() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("huge.gif");
    let mut file = fs::File::create(&path)?;
    file.write_all(b"GIF89a\xff\xff\xff\xff\x00\x00\x00\x3b")?;
    assert!(decode::load(&path).is_err());
    file.set_len(300 * 1024 * 1024)?;
    assert!(decode::load(&path).is_err());
    Ok(())
}

#[test]
fn scaled_jpeg_is_bgra_oriented_and_cancellable() -> anyhow::Result<()> {
    use image::{ImageEncoder, Rgb, RgbImage, codecs::jpeg::JpegEncoder};
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("portrait.jpg");
    {
        let mut encoder = JpegEncoder::new_with_quality(fs::File::create(&path)?, 94);
        // A minimal little-endian TIFF directory with orientation 6.
        encoder.set_exif_metadata(vec![
            73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
        ])?;
        encoder.encode_image(&RgbImage::from_pixel(640, 320, Rgb([204, 114, 56])))?;
    }
    let request = decode::Request {
        edge: 160,
        ..Default::default()
    };
    let decoded = decode::load_for(&path, &request)?;
    assert_eq!(decoded.dimensions, (320, 640));
    assert_eq!(
        decoded.metadata.as_ref(),
        Some(&lumaview::metadata::read(&path))
    );
    assert!(
        lumaview::metadata::read(&path)
            .contains(&(lumaview::metadata::Field::Orientation, "6".into()))
    );
    let frame = decoded.frames[0].buffer();
    assert_eq!(frame.dimensions(), (80, 160));
    let [b, g, r, a] = frame.get_pixel(40, 80).0;
    assert!(r.abs_diff(204) < 4 && g.abs_diff(114) < 4 && b.abs_diff(56) < 4 && a == 255);
    let portrait = decode::load_for(&path, &decode::Request::fit([580, 160]))?;
    assert_eq!(portrait.frames[0].buffer().dimensions(), (80, 160));
    request.cancel.cancel();
    assert!(decode::load_for(&path, &request).is_err());
    Ok(())
}

#[test]
fn progressive_jpeg_supports_fit_and_detail_but_never_the_parallel_slot() -> anyhow::Result<()> {
    use lumaview::{region::Region, transform::Transform};
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/jpeg/progressive.jpg");
    let mut preview = decode::Request::fit([32, 24]);
    preview.preload_budget = Some(1024 * 1024);
    let small = decode::load_for(&path, &preview)?;
    assert_eq!(small.dimensions, (65, 49));
    assert!(small.frames[0].buffer().width() < 65);
    assert!(decode::small_jpeg_preview(&path, &preview).is_err());
    let image = decode::load(&path)?;
    let area = Region {
        x: 7,
        y: 11,
        width: 43,
        height: 21,
    };
    let part = decode::read_region(
        &path,
        area,
        Transform::default(),
        &decode::Cancel::default(),
    )?;
    for (x, y, pixel) in part.buffer().enumerate_pixels() {
        let expected = image.frames[0].buffer().get_pixel(x + area.x, y + area.y);
        assert!(
            pixel
                .0
                .iter()
                .zip(expected.0)
                .all(|(a, b)| a.abs_diff(b) <= 1)
        );
    }
    Ok(())
}

#[test]
fn extra_preview_slot_accepts_only_small_sequential_color_jpeg() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let jpeg = temp.path().join("color.jpg");
    let mono = temp.path().join("mono.jpg");
    let png = temp.path().join("image.png");
    let rgb = image::RgbImage::from_fn(800, 400, |x, y| image::Rgb([x as u8, y as u8, 64]));
    rgb.save(&jpeg)?;
    rgb.save(&png)?;
    image::GrayImage::from_pixel(160, 80, image::Luma([172])).save(&mono)?;
    let mut request = decode::Request::fit([105, 80]);
    assert!(decode::small_jpeg_preview(&jpeg, &request).is_err());
    request.preload_budget = Some(12 * 1024 * 1024 + 1);
    assert!(decode::small_jpeg_preview(&jpeg, &request).is_err());
    request.preload_budget = Some(105 * 53 * 4);
    assert!(decode::small_jpeg_preview(&jpeg, &request).is_err());
    request.preload_budget = Some(12 * 1024 * 1024);
    for file in [mono, png] {
        assert!(decode::small_jpeg_preview(&file, &request).is_err());
        assert!(decode::load_for(&file, &request).is_ok());
    }
    let first = decode::small_jpeg_preview(&jpeg, &request)?;
    let normal = decode::load_for(&jpeg, &request)?;
    assert_eq!(first.frames[0].buffer(), normal.frames[0].buffer());
    request.cancel.cancel();
    assert!(decode::small_jpeg_preview(&jpeg, &request).is_err());
    Ok(())
}

#[test]
fn grayscale_jpeg_stays_opaque_and_neutral() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("mono.jpg");
    image::GrayImage::from_pixel(160, 80, image::Luma([172])).save(&path)?;
    for edge in [40, 1024] {
        let decoded = decode::load_for(
            &path,
            &decode::Request {
                edge,
                ..Default::default()
            },
        )?;
        let [b, g, r, a] = decoded.frames[0].buffer().get_pixel(1, 1).0;
        assert_eq!([r, g, b, a], [172, 172, 172, 255]);
    }
    Ok(())
}

#[test]
fn incremental_changes_preserve_selection_and_choose_a_successor() {
    let mut catalog = Catalog::default();
    catalog.apply([
        ("9.png".into(), true),
        ("2.png".into(), true),
        ("10.png".into(), true),
    ]);
    catalog.select(1);
    catalog.apply([("3.png".into(), true), ("2.png".into(), false)]);
    assert_eq!(catalog.current(), Some(Path::new("9.png")));
    catalog.apply([("9.png".into(), false)]);
    assert_eq!(catalog.current(), Some(Path::new("10.png")));
    catalog.apply([("10.png".into(), false)]);
    assert_eq!(catalog.current(), Some(Path::new("3.png")));
    catalog.apply([("3.png".into(), false)]);
    assert_eq!(catalog.current(), None);
}

#[test]
fn jpeg_scanline_crop_matches_original_pixels() -> anyhow::Result<()> {
    use lumaview::{region::Region, transform::Transform};
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("crop.jpg");
    image::RgbImage::from_fn(501, 303, |x, y| {
        image::Rgb([x as u8, y as u8, (x ^ y) as u8])
    })
    .save(&path)?;
    let decoded = decode::load(&path)?;
    let area = Region {
        x: 117,
        y: 99,
        width: 131,
        height: 65,
    };
    for op in [
        Transform::default(),
        Transform::default().turn(true),
        Transform::default().vertical(),
    ] {
        let output = decode::read_region(&path, area, op, &decode::Cancel::default())?;
        let reference = op
            .apply(decoded.frames[0].buffer(), 501, 303)
            .expect("fixture");
        let crop = image::imageops::crop_imm(&reference, area.x, area.y, area.width, area.height)
            .to_image();
        assert!(
            crop.iter()
                .zip(output.buffer().iter())
                .all(|(a, b)| a.abs_diff(*b) < 2)
        );
        assert_eq!(output.buffer().dimensions(), crop.dimensions());
    }
    Ok(())
}

#[test]
fn preload_limit_is_checked_before_decoding_without_restricting_foreground() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let pixels = image::RgbImage::from_pixel(256, 128, image::Rgb([44, 160, 228]));
    for ext in ["jpg", "png", "webp", "gif", "bmp", "tiff"] {
        let file = dir.path().join(format!("sample.{ext}"));
        pixels.save(&file)?;
        let small = decode::Request {
            edge: 128,
            preload_budget: Some(1024),
            ..Default::default()
        };
        assert!(decode::load_for(&file, &small).is_err(), "{ext}");
        assert_eq!(decode::load(&file)?.dimensions, (256, 128));
    }
    let svg = dir.path().join("sample.svg");
    fs::write(
        &svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="8"/>"#,
    )?;
    let large_vector = decode::Request {
        edge: 2048,
        preload_budget: Some(8192),
        ..Default::default()
    };
    assert!(decode::load_for(&svg, &large_vector).is_err());
    Ok(())
}

#[test]
fn missing_recent_file_keeps_its_position_and_recovers_on_arrival() -> anyhow::Result<()> {
    use lumaview::catalog::Step;
    let dir = tempfile::tempdir()?;
    let path = |i| dir.path().join(format!("shot{i}.jpg"));
    fs::write(path(2), b"")?;
    let mut list = Catalog::scan(dir.path(), Some(&path(1)), |_| true)?;
    assert!(list.is_missing());
    assert_eq!(list.current(), None);
    assert_eq!(list.len(), 1);
    assert_eq!(list.target(Step::Next, false), Some(0));
    assert_eq!(list.target(Step::Previous, false), None);
    assert_eq!(list.target(Step::Previous, true), Some(0));
    list.apply([(path(0), true), (path(7), true)]);
    assert_eq!(list.target(Step::Next, false), Some(1));
    assert_eq!(list.target(Step::Previous, false), Some(0));
    list.apply([(path(1), true)]);
    assert_eq!(list.current(), Some(path(1).as_path()));
    list.locate(&path(80));
    assert_eq!(list.target(Step::Next, false), None);
    assert_eq!(list.target(Step::Next, true), Some(0));
    assert_eq!(list.select(2), Some(path(2)));
    assert!(!list.is_missing());
    Ok(())
}

#[test]
fn jpeg_preload_budgets_the_native_scale_step_not_just_the_requested_box() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("scale.jpg");
    image::RgbImage::from_pixel(800, 400, image::Rgb([19, 35, 57])).save(&path)?;
    let mut request = decode::Request::fit([105, 80]);
    // Fits the 105 x 53 target. The next native JPEG scale is 200 x 100.
    request.preload_budget = Some(105 * 53 * 4);
    assert!(decode::load_for(&path, &request).is_err());
    request.preload_budget = Some(200 * 100 * 4);
    let image = decode::load_for(&path, &request)?;
    assert_eq!(image.frames[0].buffer().dimensions(), (105, 53));
    Ok(())
}
