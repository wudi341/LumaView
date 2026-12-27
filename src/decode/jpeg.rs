use super::*;
use crate::{region::Region, transform::Transform};
use zune_jpeg::{ScanlineReadStatus, ScanlineStatus};

use image::{RgbaImage, metadata::Orientation};
use zune_jpeg::{
    JpegDecoder, JpegScale,
    zune_core::{colorspace::ColorSpace, options::DecoderOptions},
};

struct Header<R> {
    decoder: JpegDecoder<R>,
    layout: ColorSpace,
    orientation: Orientation,
    dimensions: (u32, u32),
    fit_edge: u32,
    sequential_rows: bool,
    coefficients: u64,
}

/// zune-jpeg 0.5.19 holds 64 signed 16-bit values and one non-zero mask
/// per DCT block for progressive and multi-scan images. Round up to MCU
/// boundaries, including chroma padding on odd image dimensions.
fn coefficient_bytes(w: u32, h: u32, planes: &[zune_jpeg::PlaneInfo]) -> Result<u64> {
    ensure!(
        w <= MAX_EDGE && h <= MAX_EDGE && planes.len() <= 4,
        "Invalid JPEG planes"
    );
    let mut max_h = 1;
    let mut max_v = 1;
    let mut blocks = 0;
    for plane in planes {
        let (horizontal, vertical) = (
            plane.horizontal_sampling_factor as u64,
            plane.vertical_sampling_factor as u64,
        );
        ensure!(
            horizontal <= 4 && vertical <= 4,
            "Invalid JPEG sampling factors"
        );
        max_h = max_h.max(horizontal);
        max_v = max_v.max(vertical);
        blocks += horizontal * vertical;
    }
    ensure!((1..=64).contains(&blocks), "Invalid JPEG component count");
    let columns = u64::from(w).div_ceil(8 * max_h);
    let rows = u64::from(h).div_ceil(8 * max_v);
    Ok(columns * rows * blocks * (64 * 2 + 8))
}

fn open<R: BufRead + Seek>(reader: R, request: &Request) -> Result<Header<R>> {
    let options = DecoderOptions::default()
        .set_max_width(MAX_EDGE as usize)
        .set_max_height(MAX_EDGE as usize)
        .jpeg_set_max_metadata_size(8 * MIB as usize)
        .jpeg_set_max_scans(128)
        .jpeg_set_out_colorspace(ColorSpace::BGRA);
    let mut decoder = JpegDecoder::new_with_options(reader, options);
    let token = request.cancel.clone();
    decoder.set_cancel(move || token.is_cancelled());
    decoder.decode_headers().context("Invalid JPEG header")?;
    // The codec supports direct BGRA only for YCbCr. Monochrome and
    // CMYK/YCCK cameras need neutral expansion or its RGB conversion.
    let layout = match decoder.input_colorspace() {
        Some(ColorSpace::YCbCr) => ColorSpace::BGRA,
        Some(ColorSpace::Luma) => ColorSpace::Luma,
        _ => ColorSpace::RGB,
    };
    decoder.set_options(options.jpeg_set_out_colorspace(layout));
    let info = decoder.info().context("No JPEG dimensions")?;
    let (w, h) = (u32::from(info.width), u32::from(info.height));
    let orientation = decoder
        .exif()
        .and_then(|bytes| Orientation::from_exif_chunk(bytes))
        .unwrap_or(Orientation::NoTransforms);
    let (ow, oh) = Transform::from(orientation).dimensions((w, h));
    // A sequential multi-scan JPEG can require whole-image coefficients
    // just like a progressive one. Ask the decoder, not only the SOF marker.
    let rows = info.sof.is_sequential_dct() && decoder.buffers_all_coefficients() == Some(false);
    check_dimensions(ow, oh, request, rows)?;
    let fit_edge = request.jpeg_edge(ow, oh);
    request.check_projection(ow, oh, fit_edge)?;
    let coefficients = if decoder.buffers_all_coefficients() == Some(true) {
        let planes = decoder
            .raw_output()
            .layout()
            .context("Invalid JPEG planes")?;
        let bytes = coefficient_bytes(w, h, &planes)?;
        ensure!(
            bytes <= request.raster_budget(),
            "JPEG buffer exceeds safe limits"
        );
        bytes
    } else {
        0
    };
    Ok(Header {
        decoder,
        layout,
        orientation,
        dimensions: (w, h),
        fit_edge,
        sequential_rows: rows,
        coefficients,
    })
}

/// Decode a reduced IDCT directly into BGRA. This also avoids creating a
/// full-size intermediate RGB buffer when the window is smaller than the photo.
pub(super) fn read(
    reader: impl BufRead + Seek,
    file_bytes: u64,
    request: &Request,
    preview_only: bool,
) -> Result<Decoded> {
    let Header {
        mut decoder,
        layout,
        orientation,
        dimensions: (w, h),
        fit_edge: limit,
        sequential_rows,
        coefficients,
    } = open(reader, request)?;
    ensure!(
        !preview_only || (sequential_rows && layout == ColorSpace::BGRA),
        "JPEG not eligible for parallel preview"
    );
    let mut conversion = Conversion::new(decoder.icc_profile());
    let original = Transform::from(orientation).dimensions((w, h));
    let scale = [
        JpegScale::Eighth,
        JpegScale::Quarter,
        JpegScale::ThreeEighths,
        JpegScale::Half,
        JpegScale::FiveEighths,
        JpegScale::ThreeQuarters,
        JpegScale::SevenEighths,
    ]
    .into_iter()
    .filter(|_| limit < w.max(h))
    .find(|&ratio| {
        decoder
            .scaled_dimensions(ratio)
            .is_some_and(|(x, y)| x.max(y) >= limit as usize)
    });
    let (dw, dh) = scale
        .and_then(|scale| decoder.scaled_dimensions(scale))
        .unwrap_or((w as usize, h as usize));
    let bytes = dw
        .checked_mul(dh)
        .and_then(|n| n.checked_mul(4))
        .context("JPEG size overflow")?;
    ensure!(
        bytes as u64 <= request.raster_budget().saturating_sub(coefficients),
        "JPEG buffer exceeds safe limits"
    );
    // Native IDCT steps may produce more pixels than requested. Avoid
    // allocating or decoding a speculative buffer that cannot be retained.
    request.require_pixels(dw as u32, dh as u32)?;
    let mut buffer = vec![0; bytes / 4 * layout.num_components()];
    request.cancel.check()?;
    if let Some(scale) = scale {
        decoder
            .decode_scaled_into(scale, &mut buffer)
            .context("Cannot decode JPEG preview")?;
    } else {
        decoder
            .decode_into(&mut buffer)
            .context("Cannot decode JPEG")?;
    }
    request.cancel.check()?;
    let metadata = (!request.first_frame)
        .then(|| crate::metadata::from_tiff(decoder.exif().map(Vec::as_slice)));
    drop(decoder);
    let (x, y) = (dw as u32, dh as u32);
    let mut raster = match layout {
        ColorSpace::Luma => image::GrayImage::from_raw(x, y, buffer).map(DynamicImage::ImageLuma8),
        ColorSpace::RGB => image::RgbImage::from_raw(x, y, buffer).map(DynamicImage::ImageRgb8),
        _ => RgbaImage::from_raw(x, y, buffer).map(DynamicImage::ImageRgba8),
    }
    .context("Incomplete JPEG buffer")?;
    // Limit extreme aspect ratios and the gap between native IDCT steps.
    if dw.max(dh) as u32 > limit
        && (dw.max(dh) as u32 > limit.saturating_mul(3) / 2
            || dw.max(dh) > TEXTURE_EDGE as usize
            || bytes > MAX_OUTPUT_BYTES as usize)
    {
        raster = raster.thumbnail(limit, limit);
    }
    raster.apply_orientation(orientation);
    let mut bgra = raster.into_rgba8();
    let order = if layout == ColorSpace::BGRA {
        Order::Bgra
    } else {
        Order::Rgba
    };
    conversion.write_bgra(&mut bgra, order, &request.cancel)?;
    Ok(Decoded {
        metadata,
        frames: vec![Frame::new(bgra)],
        dimensions: original,
        format: Format::Raster(ImageFormat::Jpeg),
        color: conversion.status,
        scaling: Scaling::Regions,
        file_bytes,
    })
}

pub(super) fn scan(
    reader: impl BufRead + Seek,
    region: Region,
    op: Transform,
    cancel: &Cancel,
) -> Result<Frame> {
    let request = Request {
        cancel: cancel.clone(),
        ..Default::default()
    };
    let Header {
        mut decoder,
        layout,
        orientation,
        dimensions,
        coefficients,
        ..
    } = open(reader, &request)?;
    let crop = super::source_crop(region, op, orientation, dimensions)?;
    ensure!(
        u64::from(crop.width) * u64::from(crop.height) * 4
            <= MAX_BUFFER_BYTES.saturating_sub(coefficients),
        "JPEG buffer exceeds safe limits"
    );
    let mut conversion = Conversion::new(decoder.icc_profile());
    let mut scan = decoder.scanline_output();
    ensure!(
        scan.start()? == ScanlineStatus::Ready,
        "JPEG scanline data unavailable"
    );
    let row_bytes = scan.output_row_bytes().context("Unknown row size")?;
    let n = layout.num_components();
    ensure!(
        row_bytes == dimensions.0 as usize * n,
        "Unsupported scanline layout"
    );
    let mut skipped = 0;
    while skipped < crop.y as usize {
        cancel.check()?;
        let ScanlineReadStatus::RowsProcessed { rows } =
            scan.skip_scanlines(crop.y as usize - skipped)?
        else {
            anyhow::bail!("Incomplete JPEG rows")
        };
        ensure!(rows > 0, "Empty JPEG row");
        skipped += rows;
    }
    let mut input = vec![0; row_bytes * 16];
    let width = crop.width as usize;
    let mut output = RgbaImage::new(crop.width, crop.height);
    let mut written = 0;
    while written < crop.height as usize {
        cancel.check()?;
        let batch = 16.min(crop.height as usize - written);
        let ScanlineReadStatus::RowsProcessed { rows } =
            scan.read_scanlines(&mut input[..batch * row_bytes], row_bytes)?
        else {
            anyhow::bail!("Truncated JPEG region")
        };
        ensure!(rows > 0 && rows <= batch, "Invalid JPEG row count");
        for row in 0..rows {
            let start = row * row_bytes + crop.x as usize * n;
            let source = &input[start..start + width * n];
            let offset = (written + row) * width * 4;
            let target = &mut output.as_mut()[offset..offset + width * 4];
            match layout {
                ColorSpace::Luma => {
                    for (pixel, &l) in target.as_chunks_mut::<4>().0.iter_mut().zip(source) {
                        *pixel = [l, l, l, 255];
                    }
                }
                ColorSpace::RGB => {
                    for (pixel, &[r, g, b]) in target
                        .as_chunks_mut::<4>()
                        .0
                        .iter_mut()
                        .zip(source.as_chunks::<3>().0)
                    {
                        *pixel = [b, g, r, 255];
                    }
                }
                _ => target.copy_from_slice(source),
            }
        }
        written += rows;
    }
    conversion.write_bgra(&mut output, Order::Bgra, cancel)?;
    super::orient_crop(output, orientation, op)
}

/// Keep relative lookahead within the existing file buffer and track the
/// logical position without querying the OS for each entropy block.
pub(super) struct Positioned<R> {
    inner: R,
    offset: u64,
}

impl<R: Seek> Positioned<R> {
    pub(super) fn new(mut input: R) -> std::io::Result<Self> {
        Ok(Self {
            offset: input.stream_position()?,
            inner: input,
        })
    }
}

impl<R: BufRead> std::io::Read for Positioned<R> {
    #[inline]
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(out)?;
        self.offset += n as u64;
        Ok(n)
    }
}

impl<R: BufRead> BufRead for Positioned<R> {
    #[inline]
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        self.inner.fill_buf()
    }

    #[inline]
    fn consume(&mut self, n: usize) {
        self.inner.consume(n);
        self.offset += n as u64;
    }
}

impl<R: Seek> Seek for Positioned<R> {
    #[inline]
    fn stream_position(&mut self) -> std::io::Result<u64> {
        Ok(self.offset)
    }

    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        use std::io::SeekFrom;
        let movement = match pos {
            SeekFrom::Start(absolute) => {
                i64::try_from(i128::from(absolute) - i128::from(self.offset)).ok()
            }
            SeekFrom::Current(delta) => Some(delta),
            SeekFrom::End(_) => None,
        };
        if let Some(delta) = movement
            && let Some(offset) = self.offset.checked_add_signed(delta)
        {
            self.inner.seek_relative(delta)?;
            self.offset = offset;
        } else {
            self.offset = self.inner.seek(pos)?;
        }
        Ok(self.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read, SeekFrom};

    #[test]
    fn progressive_budget_counts_padded_chroma_and_masks() -> Result<()> {
        let bytes = include_bytes!("../../tests/fixtures/jpeg/progressive.jpg");
        let header = open(Cursor::new(bytes.as_slice()), &Request::default())?;
        assert!(!header.sequential_rows);
        assert_eq!(header.coefficients, 5 * 4 * 6 * 136);
        let mut decoder = header.decoder;
        let layout = decoder.raw_output().layout().context("Component planes")?;
        assert!(coefficient_bytes(8192, 5462, &layout)? < MAX_BUFFER_BYTES);
        let full = [layout[1]; 3];
        assert!(coefficient_bytes(10000, 9000, &full)? > MAX_BUFFER_BYTES);
        Ok(())
    }

    #[test]
    fn logical_position_tracks_peeks_and_relative_seeks_across_refills() -> Result<()> {
        let mut source = Cursor::new((0..=255).collect::<Vec<u8>>());
        source.set_position(5);
        let mut reader = Positioned::new(BufReader::with_capacity(12, source))?;
        assert_eq!(reader.stream_position()?, 5);
        assert_eq!(reader.fill_buf()?, &(5..17).collect::<Vec<_>>());
        reader.consume(8);
        let mut chunk = [0; 8];
        reader.read_exact(&mut chunk)?;
        assert_eq!(chunk, [13, 14, 15, 16, 17, 18, 19, 20]);
        assert_eq!(reader.stream_position()?, 21);
        assert_eq!(reader.seek(SeekFrom::Current(-2))?, 19);
        assert_eq!(reader.fill_buf()?[0], 19);
        assert_eq!(reader.seek(SeekFrom::Start(1))?, 1);
        assert!(reader.seek(SeekFrom::Current(-2)).is_err());
        assert_eq!(reader.stream_position()?, 1);
        assert_eq!(reader.seek(SeekFrom::End(-2))?, 254);
        assert!(reader.read_exact(&mut chunk).is_err());
        assert_eq!(reader.stream_position()?, 256);
        reader.rewind()?;
        assert_eq!(reader.fill_buf()?[0], 0);
        Ok(())
    }
}
