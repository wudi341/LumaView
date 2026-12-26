//! Decode local files away from the event loop.
mod color;
mod jpeg;
mod modern;
pub use color::ColorStatus;
use color::{Conversion, Order};
pub use jpeg::read_region;
pub use modern::render_vector;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Seek},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use image::{
    AnimationDecoder, DynamicImage, Frame, ImageDecoder, ImageFormat, ImageReader, Limits,
    codecs::gif::GifDecoder,
};

const MIB: u64 = 1024 * 1024;
const MAX_FILE_BYTES: u64 = 256 * MIB;
const MAX_BUFFER_BYTES: u64 = 384 * MIB;
const MAX_EDGE: u32 = 65_535;
pub const TEXTURE_EDGE: u32 = 8192;
const MAX_OUTPUT_BYTES: u64 = 128 * MIB;

#[derive(Default, Clone)]
pub struct Cancel(heifer::DecodeControl);

impl Cancel {
    pub fn cancel(&self) {
        self.0.cancel();
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
    pub fn check(&self) -> Result<()> {
        ensure!(!self.is_cancelled(), "Request superseded");
        Ok(())
    }
}

#[derive(Clone)]
pub struct Request {
    pub edge: u32,
    /// Decoded byte allowance for an adjacent image. Never applied to a user-opened file.
    pub preload_budget: Option<usize>,
    pub first_frame: bool,
    pub cancel: Cancel,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            edge: TEXTURE_EDGE,
            preload_budget: None,
            first_frame: false,
            cancel: Cancel::default(),
        }
    }
}

impl Request {
    fn speculative(&self) -> bool {
        self.first_frame || self.preload_budget.is_some()
    }

    fn require_pixels(&self, w: u32, h: u32) -> Result<()> {
        if let Some(budget) = self.preload_budget {
            ensure!(
                u64::from(w) * u64::from(h) <= budget as u64 / 4,
                "Preview exceeds preload budget"
            );
        }
        Ok(())
    }

    pub fn output_edge(&self, w: u32, h: u32) -> u32 {
        let pixels = f64::from(w) * f64::from(h);
        let scale = (MAX_OUTPUT_BYTES as f64 / (pixels * 4.)).sqrt().min(1.);
        let safe_edge = (f64::from(w.max(h)) * scale).floor() as u32;
        safe_edge.min(self.edge).clamp(1, TEXTURE_EDGE)
    }
}

fn check_size(w: u32, h: u32, request: &Request) -> Result<()> {
    let max = if request.speculative() {
        128 * MIB
    } else {
        MAX_BUFFER_BYTES
    };
    ensure!(
        w > 0 && h > 0 && w <= MAX_EDGE && h <= MAX_EDGE && u64::from(w) * u64::from(h) * 4 <= max,
        "Image dimensions exceed safe limits"
    );
    if request.preload_budget.is_some() {
        let edge = u64::from(request.output_edge(w, h));
        let projected = |value| (u64::from(value) * edge).div_ceil(u64::from(w.max(h))) as u32;
        request.require_pixels(projected(w), projected(h))?;
    }
    request.cancel.check()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Raster(ImageFormat),
    Heic,
    Heif,
    Avif,
    Svg,
}

impl std::fmt::Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::Raster(format) => format!("{format:?}"),
            other => format!("{other:?}"),
        };
        f.write_str(&name.to_ascii_uppercase())
    }
}

pub struct Decoded {
    /// BGRA (not RGBA): GPUI uploads these bytes without another conversion.
    pub frames: Vec<Frame>,
    pub dimensions: (u32, u32),
    pub format: Format,
    pub color: ColorStatus,
    pub file_bytes: u64,
}

pub fn load(path: &Path) -> Result<Decoded> {
    load_for(path, &Request::default())
}

pub fn load_for(path: &Path, request: &Request) -> Result<Decoded> {
    request.cancel.check()?;
    let metadata = fs::metadata(path).context("Cannot access this file")?;
    ensure!(metadata.is_file(), "Choose a regular image file");
    ensure!(metadata.len() <= MAX_FILE_BYTES, "File exceeds 256 MiB");
    let file = File::open(path).context("Cannot open this file")?;
    read_image(
        BufReader::with_capacity(65536, file),
        metadata.len(),
        request,
    )
}

#[cfg(test)]
fn decode(source: impl BufRead + Seek, file_bytes: u64) -> Result<Decoded> {
    read_image(source, file_bytes, &Request::default())
}

fn read_image(
    mut source: impl BufRead + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Decoded> {
    let head = source.fill_buf()?;
    if head.get(4..8) == Some(b"ftyp") {
        return modern::heif(source, file_bytes, request);
    }
    let head = head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head);
    if head.trim_ascii_start().starts_with(b"<") {
        return modern::svg(source, file_bytes, request);
    }
    let mut reader = ImageReader::new(source).with_guessed_format()?;
    let format = reader
        .format()
        .filter(|format| crate::supported(*format))
        .context("Unknown or unsupported image format")?;
    if format == ImageFormat::Jpeg {
        let mut input = reader.into_inner();
        if file_bytes <= jpeg::MEMORY_INPUT_LIMIT {
            let mut bytes = vec![0; file_bytes as usize];
            input.read_exact(&mut bytes)?;
            return jpeg::read(std::io::Cursor::new(bytes), file_bytes, request);
        }
        return jpeg::read(input, file_bytes, request);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(MAX_BUFFER_BYTES);
    if format == ImageFormat::Gif {
        return gif(reader.into_inner(), limits, file_bytes, request);
    }
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .context("Invalid or oversized image header")?;
    let (w, h) = decoder.dimensions();
    check_size(w, h, request)?;
    ensure!(
        decoder.total_bytes() <= MAX_BUFFER_BYTES,
        "Image dimensions exceed safe limits"
    );
    let mut conversion = Conversion::new(decoder.icc_profile().ok().flatten());
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut raster =
        DynamicImage::from_decoder(decoder).context("Image data is incomplete or damaged")?;
    request.cancel.check()?;
    raster.apply_orientation(orientation);
    let dimensions = (raster.width(), raster.height());
    let edge = request.output_edge(w, h);
    if dimensions.0.max(dimensions.1) > edge {
        raster = raster.thumbnail(edge, edge);
    }
    request.cancel.check()?;
    let mut pixels = raster.into_rgba8();
    conversion.write_bgra(&mut pixels, Order::Rgba, &request.cancel)?;
    Ok(Decoded {
        frames: vec![Frame::new(pixels)],
        dimensions,
        format: Format::Raster(format),
        color: conversion.status,
        file_bytes,
    })
}

fn gif(
    source: impl BufRead + Seek,
    limits: Limits,
    file_bytes: u64,
    request: &Request,
) -> Result<Decoded> {
    let mut decoder = GifDecoder::new(source).context("Invalid GIF header")?;
    decoder.set_limits(limits)?;
    let (w, h) = decoder.dimensions();
    check_size(w, h, request)?;
    let frame_bytes = u64::from(w) * u64::from(h) * 4;
    let frame_budget = if request.speculative() {
        (32 * MIB).min(request.preload_budget.unwrap_or(usize::MAX) as u64)
    } else {
        MAX_OUTPUT_BYTES
    };
    ensure!(
        w.max(h) <= TEXTURE_EDGE && frame_bytes > 0 && frame_bytes <= frame_budget,
        "GIF dimensions exceed safe limits"
    );
    let mut conversion = Conversion::new(decoder.icc_profile().ok().flatten());
    let mut frames = Vec::new();
    for frame in decoder.into_frames() {
        request.cancel.check()?;
        ensure!(
            frames.len() < 2000 && (frames.len() as u64 + 1) * frame_bytes <= frame_budget,
            "GIF exceeds the animation budget"
        );
        let mut frame = frame.context("Invalid GIF frame")?;
        conversion.write_bgra(frame.buffer_mut(), Order::Rgba, &request.cancel)?;
        frames.push(frame);
        if request.first_frame {
            break;
        }
    }
    ensure!(!frames.is_empty(), "GIF contains no frames");
    Ok(Decoded {
        frames,
        dimensions: (w, h),
        format: Format::Raster(ImageFormat::Gif),
        color: conversion.status,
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
