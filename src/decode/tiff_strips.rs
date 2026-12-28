//! Large RGB TIFFs can be read one strip at a time. The normal image
//! decoder handles tiled, planar, high-depth and unusually large strips.
use super::{Cancel, Conversion, Decoded, Format, Order, Request, Scaling, scanlines::Scanlines};
use crate::{region::Region, transform::Transform};
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, Frame, ImageFormat, metadata::Orientation};
use std::io::{Read, Seek};
use tiff::{
    ColorType,
    decoder::{ChunkType, Decoder, Limits},
    tags::{CompressionMethod, SampleFormat, Tag, Type, ValueBuffer},
};

const MAX_STRIP: usize = 4 * 1024 * 1024;

pub(super) fn candidate(header: &[u8]) -> bool {
    header.starts_with(b"II*\0") || header.starts_with(b"MM\0*")
}

struct Strips<R: Read + Seek> {
    decoder: Decoder<R>,
    width: u32,
    height: u32,
    rows_per_strip: u32,
    next_row: u32,
    loaded: Option<u32>,
    buffer: Vec<u8>,
    orientation: Orientation,
    conversion: Conversion,
}

impl<R: Read + Seek> Strips<R> {
    fn open(input: R, request: &Request) -> Result<Option<Self>> {
        let mut limits = Limits::default();
        limits.decoding_buffer_size = MAX_STRIP;
        limits.intermediate_buffer_size = 2 * MAX_STRIP;
        let mut decoder = Decoder::new(input)?.with_limits(limits);
        let (width, height) = decoder.dimensions()?;
        super::check_dimensions(width, height, request, true)?;
        if width.max(height) <= 3072
            || decoder.get_chunk_type() != ChunkType::Strip
            || decoder.colortype()? != ColorType::RGB(8)
        {
            return Ok(None);
        }
        // Embedded JPEG and other independent codecs can allocate their own
        // full images. Keep them on the existing general-purpose path.
        let compression = decoder
            .find_tag_unsigned::<u16>(Tag::Compression)?
            .unwrap_or(CompressionMethod::None.to_u16());
        if !matches!(
            CompressionMethod::from_u16(compression),
            Some(
                CompressionMethod::None
                    | CompressionMethod::LZW
                    | CompressionMethod::PackBits
                    | CompressionMethod::Deflate
                    | CompressionMethod::OldDeflate
            )
        ) {
            return Ok(None);
        }
        // Do not infer the stride from the color model alone. TIFFs can
        // contain extra samples or store each color in a separate plane.
        let layout = decoder.image_buffer_layout()?;
        let stride = width as usize * 3;
        if layout.planes != 1
            || layout.sample_format != SampleFormat::Uint
            || layout.row_stride.map(|n| n.get()) != Some(stride)
            || layout.complete_len != stride * height as usize
        {
            return Ok(None);
        }
        let first = decoder.image_chunk_buffer_layout(0)?;
        if first.len > MAX_STRIP || first.len == 0 || !first.len.is_multiple_of(stride) {
            return Ok(None);
        }
        let rows_per_strip = (first.len / stride) as u32;
        // The TIFF default RowsPerStrip is u32::MAX. Computing a rounded
        // count by adding that value can overflow for a single strip.
        ensure!(
            rows_per_strip == height || decoder.strip_count()? == height.div_ceil(rows_per_strip),
            "Inconsistent TIFF strip count"
        );
        let orientation = decoder
            .find_tag_unsigned::<u8>(Tag::Orientation)
            .ok()
            .flatten()
            .and_then(Orientation::from_exif)
            .unwrap_or(Orientation::NoTransforms);
        let (w, h) = Transform::from(orientation).dimensions((width, height));
        super::check_source(w, h, request, true)?;
        // Read the bounded ICC payload directly, without making a TIFF value
        // per byte. Distinguish an absent profile from an unreadable one.
        let mut profile = ValueBuffer::empty(Type::UNDEFINED);
        let conversion = match decoder
            .image_ifd()
            .find_tag_buf(Tag::IccProfile, &mut profile)
        {
            Ok(None) => Conversion::from_slice(None),
            Ok(Some(_)) => Conversion::from_slice(Some(profile.as_bytes())),
            Err(_) => Conversion::from_slice(Some(&[])),
        };
        Ok(Some(Self {
            decoder,
            width,
            height,
            rows_per_strip,
            next_row: 0,
            loaded: None,
            buffer: vec![0; first.len],
            orientation,
            conversion,
        }))
    }
}

impl<R: Read + Seek> Scanlines for Strips<R> {
    fn layout(&self) -> (u32, u32, usize) {
        (self.width, self.height, 3)
    }

    fn skip(&mut self, count: u32, cancel: &Cancel) -> Result<()> {
        cancel.check()?;
        ensure!(count <= self.height - self.next_row, "Invalid TIFF row");
        self.next_row += count;
        Ok(())
    }

    fn next(&mut self, cancel: &Cancel) -> Result<&[u8]> {
        cancel.check()?;
        ensure!(self.next_row < self.height, "Missing TIFF row");
        let stride = self.width as usize * 3;
        let index = self.next_row / self.rows_per_strip;
        if self.loaded != Some(index) {
            let rows = self
                .rows_per_strip
                .min(self.height - index * self.rows_per_strip);
            let len = rows as usize * stride;
            let layout = self.decoder.image_chunk_buffer_layout(index)?;
            ensure!(
                layout.len == len && layout.row_stride.map(|n| n.get()) == Some(stride),
                "Inconsistent TIFF strip layout"
            );
            self.decoder
                .read_chunk_bytes(index, &mut self.buffer[..len])?;
            self.loaded = Some(index);
        }
        let start = (self.next_row % self.rows_per_strip) as usize * stride;
        self.next_row += 1;
        Ok(&self.buffer[start..start + stride])
    }
}

pub(super) fn read(
    input: impl Read + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Option<Decoded>> {
    let Some(mut rows) = Strips::open(input, request)? else {
        return Ok(None);
    };
    let dimensions = Transform::from(rows.orientation).dimensions((rows.width, rows.height));
    let edge = request.output_edge(dimensions.0, dimensions.1);
    let mut pixels = rows.preview(edge, &request.cancel)?;
    rows.conversion
        .write_bgra(&mut pixels, Order::Rgba, &request.cancel)?;
    let mut image = DynamicImage::ImageRgba8(pixels);
    image.apply_orientation(rows.orientation);
    Ok(Some(Decoded {
        metadata: None,
        frames: vec![Frame::new(image.into_rgba8())],
        dimensions,
        format: Format::Raster(ImageFormat::Tiff),
        color: rows.conversion.status,
        scaling: Scaling::Regions,
        file_bytes,
    }))
}

pub(super) fn scan(
    input: impl Read + Seek,
    region: Region,
    op: Transform,
    cancel: &Cancel,
) -> Result<Frame> {
    let request = Request {
        cancel: cancel.clone(),
        ..Default::default()
    };
    let mut rows = Strips::open(input, &request)?.context("Cannot read TIFF region")?;
    let area = super::source_crop(region, op, rows.orientation, (rows.width, rows.height))?;
    let mut pixels = rows.crop(area, cancel)?;
    rows.conversion
        .write_bgra(&mut pixels, Order::Rgba, cancel)?;
    super::orient_crop(pixels, rows.orientation, op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{self, Cursor, SeekFrom};
    use tiff::encoder::{TiffEncoder, colortype};

    struct Counted {
        file: Cursor<Vec<u8>>,
        read: usize,
    }

    impl Read for Counted {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.file.read(buf)?;
            self.read += n;
            Ok(n)
        }
    }

    impl Seek for Counted {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.file.seek(pos)
        }
    }

    #[test]
    fn detail_reads_only_intersecting_strips_and_metadata() -> Result<()> {
        let mut file = Cursor::new(Vec::new());
        let mut encoder = TiffEncoder::new(&mut file)?;
        let mut image = encoder.new_image::<colortype::RGB8>(4096, 96)?;
        image.rows_per_strip(8)?;
        image.write_data(&vec![84; 4096 * 96 * 3])?;
        let mut input = Counted { file, read: 0 };
        for (y, strips) in [(81, 1), (87, 2), (94, 1)] {
            input.rewind()?;
            input.read = 0;
            let area = Region {
                x: 311,
                y,
                width: 19,
                height: 2,
            };
            let patch = scan(&mut input, area, Transform::default(), &Cancel::default())?;
            assert_eq!(patch.buffer().dimensions(), (19, 2));
            assert!(patch.buffer().pixels().all(|p| p.0 == [84, 84, 84, 255]));
            let expected = 4096 * 8 * 3 * strips;
            assert!(
                (expected..=expected + 4096).contains(&input.read),
                "{} bytes read",
                input.read
            );
        }
        Ok(())
    }
}
