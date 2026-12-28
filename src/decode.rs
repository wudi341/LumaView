//! Decode local files away from the event loop.
mod color;
mod jpeg;
mod modern;
mod png_rows;
mod scanlines;
mod tiff_strips;
use crate::{region::Region, transform::Transform};
pub use color::ColorStatus;
use color::{Conversion, Order};
pub use modern::render_vector;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Seek},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use image::{
    AnimationDecoder, DynamicImage, Frame, ImageDecoder, ImageFormat, ImageReader, Limits,
    codecs::{gif::GifDecoder, png::PngDecoder, webp::WebPDecoder},
    metadata::Orientation,
};

const MIB: u64 = 1024 * 1024;
pub const MAX_PARALLEL_PREVIEW_BYTES: usize = 12 * MIB as usize;
/// Source size limit for speculative JPEG decoding, independent of output pixels.
pub const MAX_JPEG_PRELOAD_BYTES: u64 = 32 * MIB;
pub const LARGE_JPEG_EDGE: u32 = 3072;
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
    /// Physical window bounds when decoding a fit preview. Apply these
    /// after resolving EXIF orientation, before choosing a native IDCT step.
    pub viewport: Option<[u32; 2]>,
    /// Allow large JPEGs to use a smaller intermediate fit during fast paging.
    pub rapid_jpeg: bool,
    /// Decoded byte allowance for an adjacent image. Never applied to a user-opened file.
    pub preload_budget: Option<usize>,
    pub first_frame: bool,
    pub cancel: Cancel,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            edge: TEXTURE_EDGE,
            viewport: None,
            rapid_jpeg: false,
            preload_budget: None,
            first_frame: false,
            cancel: Cancel::default(),
        }
    }
}

impl Request {
    fn fit_edge([width, height]: [u32; 2]) -> u32 {
        width.max(height).clamp(1, 4096)
    }

    pub fn fit(viewport: [u32; 2]) -> Self {
        Self {
            edge: Self::fit_edge(viewport),
            viewport: Some(viewport),
            ..Default::default()
        }
    }

    /// A neighbor's dimensions are unknown until the decoder reads its header.
    pub fn may_reduce_jpeg(&self) -> bool {
        self.rapid_jpeg && self.viewport.is_some() && self.edge > 1024
    }

    /// The cache, preload budget and IDCT selection must agree on the target.
    /// This limit applies only after confirming the format, including for files
    /// whose extension does not match their contents.
    pub fn jpeg_edge(&self, w: u32, h: u32) -> u32 {
        let edge = self.output_edge(w, h);
        if self.may_reduce_jpeg() && w.max(h) > LARGE_JPEG_EDGE {
            edge.min(self.edge.div_ceil(2).max(1024))
        } else {
            edge
        }
    }

    fn speculative(&self) -> bool {
        self.first_frame || self.preload_budget.is_some()
    }

    fn raster_budget(&self) -> u64 {
        if self.speculative() {
            128 * MIB
        } else {
            MAX_BUFFER_BYTES
        }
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

    fn check_projection(&self, w: u32, h: u32, edge: u32) -> Result<()> {
        if self.preload_budget.is_some() {
            let projected =
                |value| (u64::from(value) * u64::from(edge)).div_ceil(u64::from(w.max(h))) as u32;
            self.require_pixels(projected(w), projected(h))?;
        }
        Ok(())
    }

    pub fn output_edge(&self, w: u32, h: u32) -> u32 {
        let pixels = f64::from(w) * f64::from(h);
        let scale = (MAX_OUTPUT_BYTES as f64 / (pixels * 4.)).sqrt().min(1.);
        let safe_edge = (f64::from(w.max(h)) * scale).floor() as u32;
        let mut edge = safe_edge.min(self.edge);
        if let Some([vw, vh]) = self.viewport {
            let longest = u64::from(w.max(h));
            let fit = |available, source: u32| {
                (u64::from(available) * longest).div_ceil(u64::from(source.max(1)))
            };
            edge = u64::from(edge).min(fit(vw, w)).min(fit(vh, h)) as u32;
        }
        edge.clamp(1, TEXTURE_EDGE)
    }
}

fn check_size(w: u32, h: u32, request: &Request) -> Result<()> {
    check_source(w, h, request, false)
}

/// Decoders that shrink directly from the bitstream or rows need not
/// allocate an entire source canvas. Keep the same absolute file bounds
/// and independently check the actual decoded allocation before use.
fn check_dimensions(w: u32, h: u32, request: &Request, reduced: bool) -> Result<()> {
    let max = if reduced {
        MAX_BUFFER_BYTES
    } else {
        request.raster_budget()
    };
    ensure!(
        w > 0 && h > 0 && w <= MAX_EDGE && h <= MAX_EDGE && u64::from(w) * u64::from(h) * 4 <= max,
        "Image dimensions exceed safe limits"
    );
    request.cancel.check()
}

fn check_source(w: u32, h: u32, request: &Request, reduced: bool) -> Result<()> {
    check_dimensions(w, h, request, reduced)?;
    request.check_projection(w, h, request.output_edge(w, h))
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

/// Let the backend describe its upgrade path. In particular, the maximum
/// SVG raster size depends on features in the specific document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scaling {
    Raster,
    Regions,
    Vector { max_edge: u32 },
}

pub struct Decoded {
    /// Some(empty) means the decoder already checked for EXIF.
    pub metadata: Option<crate::metadata::Summary>,
    /// BGRA (not RGBA): GPUI uploads these bytes without another conversion.
    pub frames: Vec<Frame>,
    pub dimensions: (u32, u32),
    pub format: Format,
    pub color: ColorStatus,
    pub scaling: Scaling,
    pub file_bytes: u64,
}

pub fn load(path: &Path) -> Result<Decoded> {
    load_for(path, &Request::default())
}

/// The second, speculative slot must never run an unrestricted codec
/// alongside foreground work. Only a bounded, sequential JPEG is eligible.
pub fn small_jpeg_preview(path: &Path, request: &Request) -> Result<Decoded> {
    request.cancel.check()?;
    ensure!(
        request
            .preload_budget
            .is_some_and(|bytes| bytes <= MAX_PARALLEL_PREVIEW_BYTES),
        "Expected a bounded preview"
    );
    let file = File::open(path)?;
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_JPEG_PRELOAD_BYTES,
        "Large file deferred"
    );
    let input = jpeg::Positioned::new(BufReader::with_capacity(65536, file))?;
    jpeg::read(input, meta.len(), request, true)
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

fn identify<R: BufRead + Seek>(mut source: R) -> Result<ImageReader<R>> {
    // ImageReader 0.25 probes 16 bytes then seeks back to the start, which
    // discards the first 64 KiB of a BufReader. Borrow the buffered header
    // when available. Short reads still need the multi-read probing path.
    if let Some(header) = source.fill_buf()?.get(..16) {
        let format = image::guess_format(header).context("Unknown or unsupported image format")?;
        Ok(ImageReader::with_format(source, format))
    } else {
        Ok(ImageReader::new(source).with_guessed_format()?)
    }
}

fn read_image(
    mut source: impl BufRead + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Decoded> {
    let head = source.fill_buf()?;
    let large_preload = request.preload_budget.is_some() && file_bytes > MAX_JPEG_PRELOAD_BYTES;
    if large_preload {
        ensure!(
            file_bytes <= 128 * MIB && png_rows::candidate(head),
            "Large file deferred"
        );
    }
    if head.get(4..8) == Some(b"ftyp") {
        return modern::heif(source, file_bytes, request);
    }
    let head = head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head);
    if head.trim_ascii_start().starts_with(b"<") {
        return modern::svg(source, file_bytes, request);
    }
    if tiff_strips::candidate(head) {
        if let Some(decoded) = tiff_strips::read(&mut source, file_bytes, request)? {
            return Ok(decoded);
        }
        source.rewind()?;
    } else if png_rows::candidate(head) {
        if let Some(decoded) = png_rows::read(&mut source, file_bytes, request)? {
            return Ok(decoded);
        }
        ensure!(!large_preload, "Large file deferred");
        source.rewind()?;
    }
    let mut reader = identify(source)?;
    let format = reader
        .format()
        .filter(|format| crate::supported(*format))
        .context("Unknown or unsupported image format")?;
    if format == ImageFormat::Jpeg {
        return jpeg::read(
            jpeg::Positioned::new(reader.into_inner())?,
            file_bytes,
            request,
            false,
        );
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(request.raster_budget());
    match format {
        ImageFormat::Gif => {
            let mut decoder = GifDecoder::new(reader.into_inner()).context("Invalid GIF header")?;
            decoder.set_limits(limits)?;
            animation(decoder, format, file_bytes, request, |gif| {
                Ok(gif.into_frames())
            })
        }
        ImageFormat::WebP => {
            let mut decoder =
                WebPDecoder::new(reader.into_inner()).context("Invalid WebP header")?;
            decoder.set_limits(limits)?;
            if decoder.has_animation() {
                animation(decoder, format, file_bytes, request, |webp| {
                    Ok(webp.into_frames())
                })
            } else {
                still(decoder, format, file_bytes, request)
            }
        }
        ImageFormat::Png => {
            let decoder = PngDecoder::with_limits(reader.into_inner(), limits)
                .context("Invalid or oversized PNG header")?;
            // image's APNG compositor accepts 8-bit channels only. Preserve
            // the normal PNG fallback image for files with higher bit depth.
            if decoder.is_apng()?
                && decoder.color_type().bits_per_pixel()
                    == u16::from(decoder.color_type().channel_count()) * 8
            {
                animation(decoder, format, file_bytes, request, |png| {
                    Ok(png.apng()?.into_frames())
                })
            } else {
                still(decoder, format, file_bytes, request)
            }
        }
        _ => {
            reader.limits(limits);
            let decoder = reader
                .into_decoder()
                .context("Invalid or oversized image header")?;
            still(decoder, format, file_bytes, request)
        }
    }
}

fn still(
    mut decoder: impl ImageDecoder,
    format: ImageFormat,
    file_bytes: u64,
    request: &Request,
) -> Result<Decoded> {
    let (w, h) = decoder.dimensions();
    check_dimensions(w, h, request, false)?;
    ensure!(
        decoder.total_bytes() <= request.raster_budget(),
        "Image dimensions exceed safe limits"
    );
    let mut conversion = Conversion::new(decoder.icc_profile().ok().flatten());
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let (ow, oh) = Transform::from(orientation).dimensions((w, h));
    let edge = request.output_edge(ow, oh);
    check_size(ow, oh, request)?;
    let mut raster =
        DynamicImage::from_decoder(decoder).context("Image data is incomplete or damaged")?;
    request.cancel.check()?;
    // Fit in sensor coordinates. Swapping axes leaves the longest edge
    // unchanged. In particular, a portrait must not need a second full
    // source raster just to rotate a window-sized preview.
    if w.max(h) > edge {
        raster = raster.thumbnail(edge, edge);
    }
    request.cancel.check()?;
    if orientation != Orientation::NoTransforms {
        // The display is eight bits per channel. A high-depth rotation can
        // otherwise allocate another full 16-bit or floating-point buffer.
        if raster.color().bytes_per_pixel() > 4 {
            raster = DynamicImage::ImageRgba8(raster.into_rgba8());
        }
        raster.apply_orientation(orientation);
        request.cancel.check()?;
    }
    let mut pixels = raster.into_rgba8();
    conversion.write_bgra(&mut pixels, Order::Rgba, &request.cancel)?;
    Ok(Decoded {
        metadata: None,
        frames: vec![Frame::new(pixels)],
        dimensions: (ow, oh),
        format: Format::Raster(format),
        color: conversion.status,
        scaling: Scaling::Raster,
        file_bytes,
    })
}

/// Compositors return one full RGBA canvas per frame. Check the canvas
/// before constructing the iterator, and debit its capacity for every frame.
fn animation<'a, D: ImageDecoder>(
    mut decoder: D,
    format: ImageFormat,
    file_bytes: u64,
    request: &Request,
    into_frames: impl FnOnce(D) -> image::ImageResult<image::Frames<'a>>,
) -> Result<Decoded> {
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
        "Animation dimensions exceed safe limits"
    );
    let mut conversion = Conversion::new(decoder.icc_profile().ok().flatten());
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut frames = Vec::new();
    let mut remaining = frame_budget;
    for frame in into_frames(decoder)? {
        request.cancel.check()?;
        ensure!(
            frames.len() < 2000 && frame_bytes <= remaining,
            "Animation exceeds the frame budget"
        );
        let mut frame = frame.context("Invalid animation frame")?;
        ensure!(
            frame.buffer().dimensions() == (w, h),
            "Invalid frame canvas"
        );
        if orientation != Orientation::NoTransforms {
            let mut raster = DynamicImage::ImageRgba8(std::mem::take(frame.buffer_mut()));
            raster.apply_orientation(orientation);
            *frame.buffer_mut() = raster.into_rgba8();
        }
        remaining = remaining
            .checked_sub(frame.buffer().as_raw().capacity() as u64)
            .context("Animation exceeds the frame budget")?;
        conversion.write_bgra(frame.buffer_mut(), Order::Rgba, &request.cancel)?;
        frames.push(frame);
        if request.first_frame {
            break;
        }
    }
    ensure!(!frames.is_empty(), "Animation contains no frames");
    Ok(Decoded {
        metadata: None,
        frames,
        dimensions: crate::transform::Transform::from(orientation).dimensions((w, h)),
        format: Format::Raster(format),
        color: conversion.status,
        scaling: Scaling::Raster,
        file_bytes,
    })
}

/// Decode an original-pixel rectangle, accounting for both file and display orientation.
pub fn read_region(path: &Path, region: Region, op: Transform, cancel: &Cancel) -> Result<Frame> {
    cancel.check()?;
    ensure!(region.suitable(), "Invalid detail region");
    let meta = fs::metadata(path)?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_FILE_BYTES,
        "Invalid detail file"
    );
    let mut input = BufReader::with_capacity(65536, File::open(path)?);
    let header = input.fill_buf()?;
    if header.starts_with(b"\x89PNG\r\n\x1a\n") {
        return png_rows::scan(input, region, op, cancel);
    }
    if tiff_strips::candidate(header) {
        return tiff_strips::scan(input, region, op, cancel);
    }
    ensure!(
        header.starts_with(&[0xff, 0xd8]),
        "Image does not support region decoding"
    );
    jpeg::scan(jpeg::Positioned::new(input)?, region, op, cancel)
}

fn source_crop(
    region: Region,
    op: Transform,
    orientation: Orientation,
    dimensions: (u32, u32),
) -> Result<Region> {
    let auto = Transform::from(orientation);
    region
        .source(op, auto.dimensions(dimensions))
        .and_then(|r| r.source(auto, dimensions))
        .context("Region no longer matches the file")
}

fn orient_crop(pixels: image::RgbaImage, orientation: Orientation, op: Transform) -> Result<Frame> {
    let mut image = DynamicImage::ImageRgba8(pixels);
    image.apply_orientation(orientation);
    let mut buffer = image.into_rgba8();
    if op != Transform::default() {
        buffer = op
            .apply(&buffer, buffer.width(), buffer.height())
            .context("Cannot transform crop")?;
    }
    Ok(Frame::new(buffer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::io::Cursor;

    #[test]
    fn probing_preserves_the_file_buffer_and_handles_partial_headers() -> Result<()> {
        let bytes = include_bytes!("../tests/fixtures/jpeg/progressive.jpg");
        let source = BufReader::with_capacity(65536, Cursor::new(bytes.as_slice()));
        let reader = identify(source)?;
        assert_eq!(reader.format(), Some(ImageFormat::Jpeg));
        assert_eq!(reader.into_inner().buffer(), bytes.as_slice());
        let source = BufReader::with_capacity(2, Cursor::new(bytes.as_slice()));
        let reader = identify(source)?;
        assert_eq!(reader.format(), Some(ImageFormat::Jpeg));
        assert_eq!(reader.into_inner().stream_position()?, 0);
        Ok(())
    }

    #[test]
    fn fit_targets_the_displayed_pixels_after_orientation() {
        let request = Request::fit([980, 680]);
        assert_eq!(request.output_edge(8192, 5462), 980);
        assert_eq!(request.output_edge(5462, 8192), 680);
        assert_eq!(request.output_edge(820, 410), 820);
        assert_eq!(request.output_edge(1200, 1200), 680);
        assert_eq!(Request::fit([3600, 2120]).output_edge(4000, 3000), 2827);
        assert_eq!(Request::fit([8000, 7000]).output_edge(8000, 6000), 4096);
    }

    #[test]
    fn rapid_fit_uses_the_incoming_jpeg_dimensions_and_respects_the_viewport() {
        let paging = Request {
            rapid_jpeg: true,
            ..Request::fit([1960, 1360])
        };
        assert_eq!(paging.jpeg_edge(1920, 1080), 1920);
        assert_eq!(paging.jpeg_edge(1080, 1920), 1360);
        assert_eq!(paging.jpeg_edge(3072, 1728), 1960);
        assert_eq!(paging.jpeg_edge(3840, 2160), 1024);
        assert_eq!(paging.jpeg_edge(2160, 3840), 1024);
        assert_eq!(paging.output_edge(3840, 2160), 1960);
        let small = Request {
            rapid_jpeg: true,
            ..Request::fit([500, 300])
        };
        assert_eq!(small.jpeg_edge(3840, 2160), 500);
        assert_eq!(small.jpeg_edge(2160, 3840), 300);
    }

    #[test]
    fn only_bounded_decoders_can_preload_large_sources() -> Result<()> {
        let mut request = Request::fit([980, 680]);
        request.preload_budget = Some(3 * MIB as usize);
        check_source(8192, 5462, &request, true)?;
        assert!(check_source(8192, 5462, &request, false).is_err());
        assert!(check_source(65535, 65535, &request, true).is_err());
        request.preload_budget = Some(2 * MIB as usize);
        assert!(check_source(8192, 5462, &request, true).is_err());
        request.cancel.cancel();
        assert!(check_source(64, 64, &request, true).is_err());
        Ok(())
    }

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
