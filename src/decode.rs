//! Decode local files away from the event loop.
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Seek},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use image::{DynamicImage, Frame, ImageDecoder, ImageFormat, ImageReader, Limits};

const MIB: u64 = 1024 * 1024;
const MAX_FILE_BYTES: u64 = 256 * MIB;
const MAX_BUFFER_BYTES: u64 = 384 * MIB;
const MAX_EDGE: u32 = 65_535;
const TEXTURE_EDGE: u32 = 4096;

pub struct Decoded {
    /// BGRA (not RGBA): GPUI uploads these bytes without another conversion.
    pub frames: Vec<Frame>,
    pub dimensions: (u32, u32),
    pub format: ImageFormat,
    pub file_bytes: u64,
}

pub fn load(path: &Path) -> Result<Decoded> {
    let metadata = fs::metadata(path).context("Cannot access this file")?;
    ensure!(metadata.is_file(), "Choose a regular image file");
    ensure!(metadata.len() <= MAX_FILE_BYTES, "File exceeds 256 MiB");
    let file = File::open(path).context("Cannot open this file")?;
    decode(BufReader::new(file), metadata.len())
}

fn decode(source: impl BufRead + Seek, file_bytes: u64) -> Result<Decoded> {
    let mut reader = ImageReader::new(source).with_guessed_format()?;
    let format = reader
        .format()
        .filter(|format| crate::supported(*format))
        .context("Unknown or unsupported image format")?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(MAX_BUFFER_BYTES);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .context("Invalid or oversized image header")?;
    let (w, h) = decoder.dimensions();
    ensure!(
        w > 0
            && h > 0
            && u64::from(w) * u64::from(h) * 4 <= MAX_BUFFER_BYTES
            && decoder.total_bytes() <= MAX_BUFFER_BYTES,
        "Image dimensions exceed safe limits"
    );
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut raster =
        DynamicImage::from_decoder(decoder).context("Image data is incomplete or damaged")?;
    raster.apply_orientation(orientation);
    let dimensions = (raster.width(), raster.height());
    if dimensions.0.max(dimensions.1) > TEXTURE_EDGE {
        raster = raster.thumbnail(TEXTURE_EDGE, TEXTURE_EDGE);
    }
    let mut pixels = raster.into_rgba8();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(Decoded {
        frames: vec![Frame::new(pixels)],
        dimensions,
        format,
        file_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::io::Cursor;

    #[test]
    fn gpu_channel_order_preserves_alpha() -> Result<()> {
        let pixels = RgbaImage::from_pixel(4, 3, Rgba([11, 23, 42, 88]));
        let mut bytes = Cursor::new(Vec::new());
        pixels.write_to(&mut bytes, ImageFormat::Png)?;
        bytes.set_position(0);
        let image = decode(bytes, 0)?;
        assert_eq!(image.dimensions, (4, 3));
        assert_eq!(image.frames[0].buffer().get_pixel(2, 2).0, [42, 23, 11, 88]);
        Ok(())
    }

    #[test]
    fn rejects_invalid_data_and_non_images() {
        for bytes in [
            b"".as_slice(),
            b"\x89PNG\r\n\x1a\n",
            b"GIF89a",
            b"not an image",
        ] {
            assert!(decode(Cursor::new(bytes), bytes.len() as u64).is_err());
        }
    }
}
