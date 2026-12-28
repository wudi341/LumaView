//! Row-oriented previews and pixel-accurate crops for large, noninterlaced PNGs.
//! The decoder still has to inflate preceding scanlines to reconstruct filters.
use super::{
    Cancel, Conversion, Decoded, Format, Order, Request, check_source, scanlines::Scanlines,
};
use crate::{region::Region, transform::Transform};
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, Frame, ImageFormat, metadata::Orientation};
use std::io::{BufRead, Seek};

pub(super) fn candidate(header: &[u8]) -> bool {
    if header.len() < 29 || !header.starts_with(b"\x89PNG\r\n\x1a\n") {
        return false;
    }
    // This only routes the request. The PNG decoder validates all header data.
    let dimension =
        |i| u32::from_be_bytes([header[i], header[i + 1], header[i + 2], header[i + 3]]);
    header[28] == 0 && dimension(16).max(dimension(20)) > 3072
}

struct Rows<R: BufRead + Seek> {
    reader: png::Reader<R>,
    width: u32,
    height: u32,
    channels: usize,
    buffer: Vec<u8>,
    sixteen_bit: bool,
    orientation: Orientation,
    conversion: Conversion,
}

impl<R: BufRead + Seek> Rows<R> {
    fn open(input: R, request: &Request) -> Result<Option<Self>> {
        let mut decoder = png::Decoder::new_with_limits(
            input,
            png::Limits {
                bytes: 16 * 1024 * 1024,
            },
        );
        decoder.set_ignore_text_chunk(true);
        decoder.set_transformations(png::Transformations::EXPAND);
        let info = decoder.read_header_info()?;
        let (width, height) = (info.width, info.height);
        super::check_dimensions(width, height, request, true)?;
        let reader = decoder.read_info()?;
        let info = reader.info();
        let (layout, depth) = reader.output_color_type();
        if info.interlaced || info.animation_control.is_some() {
            return Ok(None);
        }
        ensure!(layout != png::ColorType::Indexed, "Unexpanded PNG palette");
        let orientation = info
            .exif_metadata
            .as_deref()
            .and_then(Orientation::from_exif_chunk)
            .unwrap_or(Orientation::NoTransforms);
        let (ow, oh) = Transform::from(orientation).dimensions((width, height));
        check_source(ow, oh, request, true)?;
        let conversion = Conversion::from_slice(info.icc_profile.as_deref());
        let sixteen_bit = depth == png::BitDepth::Sixteen;
        let length = width as usize * layout.samples() * if sixteen_bit { 2 } else { 1 };
        ensure!(
            reader.output_line_size(width) == Some(length),
            "Incorrect PNG row length"
        );
        Ok(Some(Self {
            reader,
            width,
            height,
            channels: layout.samples(),
            buffer: vec![0; length],
            sixteen_bit,
            orientation,
            conversion,
        }))
    }
}

impl<R: BufRead + Seek> Scanlines for Rows<R> {
    fn layout(&self) -> (u32, u32, usize) {
        (self.width, self.height, self.channels)
    }

    fn next(&mut self, cancel: &Cancel) -> Result<&[u8]> {
        cancel.check()?;
        self.reader
            .read_row(&mut self.buffer)?
            .context("Incomplete PNG data")?;
        if self.sixteen_bit {
            // Compact network-order samples into the front of the same row.
            // Round to the nearest 8-bit level, matching image's u16 path.
            for index in 0..self.buffer.len() / 2 {
                let sample =
                    u16::from_be_bytes([self.buffer[index * 2], self.buffer[index * 2 + 1]]);
                self.buffer[index] = ((u32::from(sample) + 128) / 257) as u8;
            }
        }
        Ok(&self.buffer[..self.width as usize * self.channels])
    }
}

pub(super) fn read(
    input: impl BufRead + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Option<Decoded>> {
    let Some(mut rows) = Rows::open(input, request)? else {
        return Ok(None);
    };
    let dimensions = Transform::from(rows.orientation).dimensions((rows.width, rows.height));
    let edge = request.output_edge(dimensions.0, dimensions.1);
    let mut pixels = rows.preview(edge, &request.cancel)?;
    ensure!(
        rows.reader.read_row(&mut rows.buffer)?.is_none(),
        "Unexpected PNG rows"
    );
    rows.reader.finish()?;
    rows.conversion
        .write_bgra(&mut pixels, Order::Rgba, &request.cancel)?;
    let mut raster = DynamicImage::ImageRgba8(pixels);
    raster.apply_orientation(rows.orientation);
    Ok(Some(Decoded {
        metadata: (!request.first_frame)
            .then(|| crate::metadata::from_tiff(rows.reader.info().exif_metadata.as_deref())),
        frames: vec![Frame::new(raster.into_rgba8())],
        dimensions,
        format: Format::Raster(ImageFormat::Png),
        color: rows.conversion.status,
        scaling: super::Scaling::Regions,
        file_bytes,
    }))
}

pub(super) fn scan(
    input: impl BufRead + Seek,
    region: Region,
    op: Transform,
    cancel: &Cancel,
) -> Result<Frame> {
    let request = Request {
        cancel: cancel.clone(),
        ..Default::default()
    };
    let mut rows = Rows::open(input, &request)?.context("Cannot read PNG region")?;
    let area = super::source_crop(region, op, rows.orientation, (rows.width, rows.height))?;
    let mut pixels = rows.crop(area, cancel)?;
    rows.conversion
        .write_bgra(&mut pixels, Order::Rgba, cancel)?;
    super::orient_crop(pixels, rows.orientation, op)
}
