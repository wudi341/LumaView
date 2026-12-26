use super::*;
use crate::{region::Region, transform::Transform};
use std::io::{Cursor, Read};
use zune_jpeg::{ScanlineReadStatus, ScanlineStatus};

pub(super) const MEMORY_INPUT_LIMIT: u64 = 64 * MIB;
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
    check_size(w, h, request)?;
    let orientation = decoder
        .exif()
        .and_then(|bytes| Orientation::from_exif_chunk(bytes))
        .unwrap_or(Orientation::NoTransforms);
    Ok(Header {
        decoder,
        layout,
        orientation,
        dimensions: (w, h),
    })
}

/// Decode a reduced IDCT directly into BGRA. This also avoids creating a
/// full-size intermediate RGB buffer when the window is smaller than the photo.
pub(super) fn read(
    reader: impl BufRead + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Decoded> {
    let Header {
        mut decoder,
        layout,
        orientation,
        dimensions: (w, h),
    } = open(reader, request)?;
    let mut conversion = Conversion::new(decoder.icc_profile());
    let original = Transform::from(orientation).dimensions((w, h));
    let limit = request.output_edge(w, h);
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
        bytes <= MAX_BUFFER_BYTES as usize,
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
        frames: vec![Frame::new(bgra)],
        dimensions: original,
        format: Format::Raster(ImageFormat::Jpeg),
        color: conversion.status,
        file_bytes,
    })
}

/// Return only the requested full-resolution JPEG pixels in display order.
/// The scanline reader still processes earlier entropy-coded rows. Only a
/// narrow band plus the requested crop is retained for sequential JPEGs.
pub fn read_region(path: &Path, region: Region, op: Transform, cancel: &Cancel) -> Result<Frame> {
    cancel.check()?;
    ensure!(region.suitable(), "Invalid detail region");
    let meta = fs::metadata(path)?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_FILE_BYTES,
        "Invalid JPEG file"
    );
    let mut file = File::open(path)?;
    if meta.len() <= MEMORY_INPUT_LIMIT {
        let mut bytes = vec![0; meta.len() as usize];
        file.read_exact(&mut bytes)?;
        scan(Cursor::new(bytes), region, op, cancel)
    } else {
        scan(BufReader::with_capacity(65536, file), region, op, cancel)
    }
}

fn scan(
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
    } = open(reader, &request)?;
    let auto = Transform::from(orientation);
    let crop = region
        .source(op, auto.dimensions(dimensions))
        .and_then(|r| r.source(auto, dimensions))
        .context("Region no longer matches the file")?;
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
    let mut image = DynamicImage::ImageRgba8(output);
    image.apply_orientation(orientation);
    let mut buffer = image.into_rgba8();
    if op != Transform::default() {
        buffer = op
            .apply(&buffer, buffer.width(), buffer.height())
            .context("Cannot transform crop")?;
    }
    Ok(Frame::new(buffer))
}
