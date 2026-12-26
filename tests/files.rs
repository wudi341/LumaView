use image::{Delay, DynamicImage, Frame, ImageFormat, Rgba, RgbaImage, codecs::gif::GifEncoder};
use lumaview::{catalog::Catalog, decode};
use std::{fs, io::Write, path::Path};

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
        assert_eq!(decoded.format, format);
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
