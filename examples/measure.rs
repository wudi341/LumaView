//! Build a repeatable, private test set and time only directory enumeration
//! and natural sorting. The harness owns the fresh output directory.
use anyhow::{Context, Result, ensure};
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder};
use lumaview::catalog::Catalog;
use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
    time::Instant,
};

fn pattern(path: &Path, width: u32, height: u32, seed: u32) -> Result<()> {
    write_photo(path, width, height, seed, false)
}

fn clockwise_exif() -> Vec<u8> {
    // Little-endian TIFF with EXIF orientation 6 (90 degrees clockwise).
    vec![
        73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
    ]
}

/// Same 24 MP raster in both files. The displayed dimensions are transposed.
fn portraits(root: &Path) -> Result<()> {
    use image::{ExtendedColorType, ImageEncoder, codecs::webp::WebPEncoder};
    use std::io::Write;
    use tiff::{
        encoder::{TiffEncoder, colortype},
        tags::Tag,
    };

    fs::create_dir(root)?;
    let (w, h) = (6000, 4000);
    let rgb = RgbImage::from_fn(w, h, |x, y| {
        // Two asymmetric marks distinguish a clockwise turn from a mirror.
        if x.abs_diff(w / 4) < w / 16 && y.abs_diff(h / 3) < h / 16 {
            return Rgb([220, 56, 62]);
        }
        if x.abs_diff(3 * w / 4) < w / 16 && y.abs_diff(2 * h / 3) < h / 16 {
            return Rgb([32, 190, 138]);
        }
        Rgb([
            (x * 255 / w) as u8,
            (y * 255 / h) as u8,
            ((x / 19 + y / 31) % 256) as u8,
        ])
    });
    let mut out = BufWriter::new(fs::File::create_new(root.join("4000x6000.tiff"))?);
    let mut tiff = TiffEncoder::new(&mut out)?;
    let mut image = tiff.new_image::<colortype::RGB8>(w, h)?;
    image.encoder().write_tag(Tag::Orientation, 6u16)?;
    image.write_data(&rgb)?;
    out.flush()?;
    let mut out = BufWriter::new(fs::File::create_new(root.join("4000x6000.webp"))?);
    let mut webp = WebPEncoder::new_lossless(&mut out);
    webp.set_exif_metadata(clockwise_exif())?;
    webp.write_image(&rgb, w, h, ExtendedColorType::Rgb8)?;
    out.flush()?;
    Ok(())
}

fn formats(root: &Path) -> Result<()> {
    use image::ImageEncoder;
    fs::create_dir(root)?;
    let pixels = RgbImage::from_fn(79, 53, |x, y| Rgb([x as u8, y as u8, 170]));
    for name in ["sample.bmp", "sample.tiff"] {
        pixels.save(root.join(name))?;
    }
    let out = fs::File::create_new(root.join("portrait.JPG"))?;
    let mut jpeg = JpegEncoder::new(out);
    jpeg.set_exif_metadata(clockwise_exif())?;
    jpeg.encode_image(&pixels)?;
    Ok(())
}

fn write_photo(path: &Path, width: u32, height: u32, seed: u32, numbered: bool) -> Result<()> {
    let mut image = RgbImage::from_fn(width, height, |x, y| {
        // At 1:1 this detail resolves into distinct lines. At preview
        // resolution it averages to gray even when the preview is enlarged.
        if width > 3000
            && (width / 2 + 256..width / 2 + 384).contains(&x)
            && y.abs_diff(height / 2) < 96
        {
            return Rgb([if x.is_multiple_of(2) { 25 } else { 230 }; 3]);
        }
        if x.abs_diff(width / 2) < width / 8 && y.abs_diff(height / 2) < height / 8 {
            return if seed.is_multiple_of(2) {
                Rgb([220, 56, 62])
            } else {
                Rgb([32, 190, 138])
            };
        }
        let wave = (x / 7 + y / 9 + seed * 27) as u8;
        let noise = (x.wrapping_mul(73939) ^ y.wrapping_mul(1933) ^ seed) as u8;
        Rgb([
            wave.wrapping_add(noise / 8),
            (y * 255 / height) as u8,
            ((x * 255 / width) as u8).wrapping_add(noise / 16),
        ])
    });
    if numbered {
        // Encode the full sequence number in large high-contrast cells
        // that survive reduced JPEG IDCT and GPU texture filtering.
        for bit in 0..16 {
            let value = if (seed | 0x8000) & (1 << bit) == 0 {
                18
            } else {
                235
            };
            let start = 8 + 3 * bit;
            for y in height * 11 / 16..height * 13 / 16 {
                for x in width * start / 64..width * (start + 3) / 64 {
                    image.put_pixel(x, y, Rgb([value; 3]));
                }
            }
        }
    }
    let mut writer = BufWriter::new(fs::File::create_new(path)?);
    if path.extension().is_some_and(|ext| ext == "png") {
        use image::{ImageEncoder, codecs::png::PngEncoder};
        PngEncoder::new(&mut writer).write_image(
            &image,
            width,
            height,
            image::ExtendedColorType::Rgb8,
        )?;
    } else if path.extension().is_some_and(|ext| ext == "tiff") {
        let mut encoder = tiff::encoder::TiffEncoder::new(&mut writer)?;
        encoder.write_image::<tiff::encoder::colortype::RGB8>(width, height, &image)?;
    } else {
        JpegEncoder::new_with_quality(&mut writer, 88).encode_image(&image)?;
    }
    std::io::Write::flush(&mut writer)?;
    Ok(())
}

fn fixtures(root: &Path, resolution: (u32, u32)) -> Result<()> {
    fs::create_dir(root).context("Supply a new directory to avoid overwriting any files")?;
    let browse = root.join("browse");
    let large = root.join("large");
    let library = root.join("scan");
    for dir in [&browse, &large, &library] {
        fs::create_dir(dir)?;
    }
    for i in 0..24 {
        pattern(
            &browse.join(format!("photo{i}.jpg")),
            resolution.0,
            resolution.1,
            i,
        )?;
    }
    pattern(&large.join("large.jpg"), 8192, 5462, 0)?;
    let mut bytes = Vec::new();
    JpegEncoder::new(&mut bytes).encode_image(&RgbImage::from_pixel(16, 16, Rgb([21, 34, 55])))?;
    for i in (1..=10000).rev() {
        fs::write(library.join(format!("image{i}.jpg")), &bytes)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let root = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .context("Pass a new output directory")?,
    );
    let resolution = match std::env::args_os().nth(2) {
        None => (1920, 1080),
        Some(flag) if flag == "--formats" => return formats(&root),
        Some(flag) if flag == "--portraits" => return portraits(&root),
        Some(flag) if flag == "--native" => {
            fs::create_dir(&root)?;
            for (w, h) in [(1920, 1080), (3840, 2160), (8192, 5462)] {
                pattern(&root.join(format!("{w}x{h}.jpg")), w, h, 0)?;
            }
            return Ok(());
        }
        Some(flag) if flag == "--4k" => (3840, 2160),
        Some(flag) if flag == "--endurance" => {
            let count: u32 = std::env::args()
                .nth(3)
                .map(|n| n.parse())
                .transpose()?
                .unwrap_or(10_000);
            ensure!((2..=10_000).contains(&count), "Use 2 to 10000 images");
            fs::create_dir(&root)?;
            for n in 0..count {
                let (w, h) = if n.is_multiple_of(1000) {
                    (8192, 5462)
                } else if n.is_multiple_of(250) {
                    (3840, 2160)
                } else if n.is_multiple_of(25) {
                    (1920, 1080)
                } else {
                    (640, 400)
                };
                write_photo(&root.join(format!("scene{n}.jpg")), w, h, n, true)?;
            }
            return Ok(());
        }
        Some(flag) if flag == "--galleries" => {
            fs::create_dir(&root)?;
            for (w, h) in [(1920, 1080), (3840, 2160), (8192, 5462)] {
                let album = root.join(format!("{w}x{h}"));
                fs::create_dir(&album)?;
                for index in 0..32 {
                    pattern(&album.join(format!("photo{index}.jpg")), w, h, index)?;
                }
            }
            return Ok(());
        }
        Some(flag) if flag == "--large" || flag == "--large-4k" || flag == "--mixed" => {
            let count: u32 = std::env::args()
                .nth(3)
                .map(|n| n.parse())
                .transpose()?
                .unwrap_or(12);
            ensure!(
                (4..=128).contains(&count) && count.is_multiple_of(2),
                "Use an even number of large images between 4 and 128"
            );
            ensure!(
                flag != "--mixed" || count.is_multiple_of(4),
                "Use complete groups of four images for --mixed"
            );
            fs::create_dir(&root)?;
            let browse = root.join("browse");
            fs::create_dir(&browse)?;
            for i in 0..count {
                // Preserve the same per-index pixels as --galleries, including
                // alternating center markers for independent X11 observation.
                let (width, height) = if flag == "--mixed" {
                    match i % 4 {
                        1 => (3840, 2160),
                        3 => (8192, 5462),
                        _ => (1920, 1080),
                    }
                } else if flag == "--large-4k" {
                    (3840, 2160)
                } else {
                    (8192, 5462)
                };
                pattern(&browse.join(format!("photo{i}.jpg")), width, height, i)?;
            }
            return Ok(());
        }
        Some(flag) if flag == "--png" || flag == "--png-4k" || flag == "--tiff" => {
            let (width, height) = if flag == "--png-4k" {
                (3840, 2160)
            } else {
                (8192, 5462)
            };
            fs::create_dir(&root)?;
            let name = if flag == "--tiff" {
                "large.tiff"
            } else {
                "large.png"
            };
            return pattern(&root.join(name), width, height, 0);
        }
        _ => {
            anyhow::bail!(
                "Expected measure OUTPUT_DIR [--4k | --large [COUNT] | --large-4k [COUNT] | --mixed [COUNT] | --endurance [COUNT] | --native | --galleries | --formats | --portraits | --png | --png-4k | --tiff]"
            )
        }
    };
    fixtures(&root, resolution)?;
    let dir = root.join("scan");
    let mut times = Vec::new();
    for _ in 0..11 {
        let begin = Instant::now();
        let list = Catalog::scan(&dir, None, |_| true)?;
        times.push(begin.elapsed().as_micros());
        ensure!(
            list.len() == 10000
                && list.at(1) == Some(dir.join("image2.jpg").as_path())
                && list.at(9999) == Some(dir.join("image10000.jpg").as_path()),
            "Unexpected natural order"
        );
        std::hint::black_box(list);
    }
    println!("{{\"scan_us\": {times:?}}}");
    Ok(())
}
