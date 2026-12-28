//! Stream bounded RGB strips and tiles. Keep the fit texture while
//! reading only the chunks intersecting an actual-size detail rectangle.
use super::{Cancel, Conversion, Decoded, Format, Order, Request, Scaling, scanlines::Scanlines};
use crate::{region::Region, transform::Transform};
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, Frame, ImageFormat, metadata::Orientation};
use std::io::{Read, Seek};
use tiff::{
    ColorType,
    decoder::{ChunkType, Decoder, DecodingResult, Limits},
    tags::{CompressionMethod, SampleFormat, Tag, Type, ValueBuffer},
};

const MAX_CHUNK: usize = 4 * 1024 * 1024;
const MAX_BAND: usize = 16 * 1024 * 1024;

pub(super) fn candidate(header: &[u8]) -> bool {
    header.starts_with(b"II*\0") || header.starts_with(b"MM\0*")
}

// One reusable band spans either a strip or a horizontal row of tiles.
// Only packed strips and single-column tiles can decode straight into it.
struct Bands {
    rows: u32,
    columns: u32,
    tile_width: u32,
    planes: u32,
    per_plane: u32,
    pixel_bytes: usize,
    first_column: u32,
    end_column: u32,
    scratch: Vec<u8>,
    pixels: Vec<u8>,
}

impl Bands {
    fn new<R: Read + Seek>(
        decoder: &mut Decoder<R>,
        width: u32,
        height: u32,
        pixel_bytes: usize,
    ) -> Result<Option<Self>> {
        let layout = decoder.image_buffer_layout()?;
        let stride = width as usize * pixel_bytes;
        let planar = layout.planes == 3;
        if !matches!(layout.planes, 1 | 3)
            || layout.sample_format != SampleFormat::Uint
            || layout.row_stride.map(|n| n.get()) != Some(stride / layout.planes)
            || layout.complete_len != stride * height as usize
        {
            return Ok(None);
        }
        let planes = layout.planes as u32;
        let first = decoder.image_chunk_buffer_layout(0)?;
        if first.len == 0 || first.len > MAX_CHUNK {
            return Ok(None);
        }
        let chunk_pixel = pixel_bytes / layout.planes;
        let (tile_width, rows) = match decoder.get_chunk_type() {
            ChunkType::Strip => {
                // The default RowsPerStrip is u32::MAX. The first real
                // strip length also handles this case without overflow.
                let step = width as usize * chunk_pixel;
                ensure!(first.len.is_multiple_of(step), "Invalid TIFF strip length");
                let rows = (first.len / step) as u32;
                ensure!(rows <= height, "Invalid TIFF strip height");
                // A single small 16-bit strip gains no working-set benefit.
                if rows == height && pixel_bytes == 6 {
                    return Ok(None);
                }
                if rows < height {
                    ensure!(
                        decoder.strip_count()? == height.div_ceil(rows) * planes,
                        "Inconsistent TIFF strip count"
                    );
                }
                (width, rows)
            }
            ChunkType::Tile => {
                // Planar tiles require padding relative to the plane index.
                // Let the general path handle these and oversized tiles.
                let w = decoder.get_tag_unsigned::<u32>(Tag::TileWidth)?;
                let h = decoder.get_tag_unsigned::<u32>(Tag::TileLength)?;
                ensure!(w != 0 && h != 0, "Invalid TIFF tile dimensions");
                if planar || u64::from(w) * u64::from(h) > (MAX_CHUNK / pixel_bytes) as u64 {
                    return Ok(None);
                }
                ensure!(
                    decoder.tile_count()? == width.div_ceil(w) * height.div_ceil(h),
                    "Inconsistent TIFF tile count"
                );
                (w, h.min(height))
            }
        };
        let columns = width.div_ceil(tile_width);
        if rows as usize > MAX_BAND / stride {
            return Ok(None);
        }
        ensure!(
            first.len == tile_width.min(width) as usize * chunk_pixel * rows as usize,
            "Inconsistent TIFF chunk size"
        );
        Ok(Some(Self {
            rows,
            columns,
            tile_width,
            planes,
            per_plane: columns * height.div_ceil(rows),
            pixel_bytes,
            first_column: 0,
            end_column: columns,
            scratch: if columns == 1 && !planar {
                Vec::new()
            } else {
                vec![0; first.len]
            },
            pixels: vec![0; stride * rows as usize],
        }))
    }

    fn restrict(&mut self, area: Region) {
        // source_crop checked the rectangle in stored coordinates. crop()
        // reads only that horizontal interval of the materialized rows.
        self.first_column = area.x / self.tile_width;
        self.end_column = (area.x + area.width).div_ceil(self.tile_width);
    }

    fn load<R: Read + Seek>(
        &mut self,
        decoder: &mut Decoder<R>,
        index: u32,
        width: u32,
        height: u32,
        cancel: &Cancel,
    ) -> Result<()> {
        let rows = self.rows.min(height - index * self.rows) as usize;
        let stride = width as usize * self.pixel_bytes;
        if self.tile_width == width && self.planes == 1 {
            check_chunk(decoder, index, stride, rows)?;
            decoder.read_chunk_bytes(index, &mut self.pixels[..rows * stride])?;
            return Ok(());
        }
        let chunk_pixel = self.pixel_bytes / self.planes as usize;
        let tile_stride = self.tile_width as usize * chunk_pixel;
        for plane in 0..self.planes {
            for column in self.first_column..self.end_column {
                cancel.check()?;
                let chunk = plane * self.per_plane + index * self.columns + column;
                let x = column * self.tile_width;
                let offset = x as usize * self.pixel_bytes;
                let bytes = self.tile_width.min(width - x) as usize * chunk_pixel;
                check_chunk(decoder, chunk, bytes, rows)?;
                let mut edge;
                let buffer;
                let chunk_data = if bytes == tile_stride {
                    let scratch = &mut self.scratch[..rows * bytes];
                    decoder.read_chunk_bytes(chunk, scratch)?;
                    &*scratch
                } else {
                    // Keep the encoded stride for the short right edge. With
                    // tiff 0.11.3, reading LZW rows and discarding padding in
                    // separate reads can report EOF on a valid final column.
                    edge = DecodingResult::U8(Vec::new());
                    decoder.read_chunk_to_buffer(&mut edge, chunk, tile_stride)?;
                    buffer = edge.as_buffer(0);
                    ensure!(
                        buffer.as_bytes().len() == rows * tile_stride,
                        "Invalid TIFF edge tile"
                    );
                    buffer.as_bytes()
                };
                for (dst, src) in self
                    .pixels
                    .chunks_exact_mut(stride)
                    .zip(chunk_data.chunks_exact(tile_stride))
                {
                    let src = &src[..bytes];
                    if self.planes == 1 {
                        dst[offset..offset + bytes].copy_from_slice(src);
                    } else {
                        let channel = plane as usize * chunk_pixel;
                        for (pixel, value) in dst
                            .chunks_exact_mut(self.pixel_bytes)
                            .zip(src.chunks_exact(chunk_pixel))
                        {
                            pixel[channel..channel + chunk_pixel].copy_from_slice(value);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn check_chunk<R: Read + Seek>(
    decoder: &mut Decoder<R>,
    index: u32,
    stride: usize,
    rows: usize,
) -> Result<()> {
    let layout = decoder.image_chunk_buffer_layout(index)?;
    ensure!(
        layout.len == rows * stride && layout.row_stride.map(|n| n.get()) == Some(stride),
        "Inconsistent TIFF chunk layout"
    );
    Ok(())
}

struct Rows<R: Read + Seek> {
    decoder: Decoder<R>,
    width: u32,
    height: u32,
    bands: Bands,
    next_row: u32,
    loaded: Option<u32>,
    orientation: Orientation,
    conversion: Conversion,
}

impl<R: Read + Seek> Rows<R> {
    fn open(input: R, request: &Request) -> Result<Option<Self>> {
        let mut limits = Limits::default();
        limits.decoding_buffer_size = MAX_CHUNK;
        limits.intermediate_buffer_size = 2 * MAX_CHUNK;
        let mut decoder = Decoder::new(input)?.with_limits(limits);
        let (width, height) = decoder.dimensions()?;
        super::check_dimensions(width, height, request, true)?;
        if width.max(height) <= 3072 && decoder.get_chunk_type() == ChunkType::Strip {
            return Ok(None);
        }
        let pixel_bytes = match decoder.colortype()? {
            ColorType::RGB(8) => 3,
            ColorType::RGB(16) => 6,
            _ => return Ok(None),
        };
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
        let orientation = decoder
            .find_tag_unsigned::<u8>(Tag::Orientation)
            .ok()
            .flatten()
            .and_then(Orientation::from_exif)
            .unwrap_or(Orientation::NoTransforms);
        let (w, h) = Transform::from(orientation).dimensions((width, height));
        super::check_source(w, h, request, true)?;
        let Some(bands) = Bands::new(&mut decoder, width, height, pixel_bytes)? else {
            return Ok(None);
        };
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
            bands,
            next_row: 0,
            loaded: None,
            orientation,
            conversion,
        }))
    }
}

impl<R: Read + Seek> Scanlines for Rows<R> {
    fn layout(&self) -> (u32, u32, usize) {
        (self.width, self.height, self.bands.pixel_bytes)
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
        let stride = self.width as usize * self.bands.pixel_bytes;
        let index = self.next_row / self.bands.rows;
        if self.loaded != Some(index) {
            self.bands
                .load(&mut self.decoder, index, self.width, self.height, cancel)?;
            self.loaded = Some(index);
        }
        let start = (self.next_row % self.bands.rows) as usize * stride;
        self.next_row += 1;
        Ok(&self.bands.pixels[start..start + stride])
    }
}

pub(super) fn read(
    input: impl Read + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Option<Decoded>> {
    let Some(mut rows) = Rows::open(input, request)? else {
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
    let mut rows = Rows::open(input, &request)?.context("Cannot read TIFF region")?;
    let area = super::source_crop(region, op, rows.orientation, (rows.width, rows.height))?;
    rows.bands.restrict(area);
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
    fn detail_skips_untouched_tile_rows_and_columns() -> Result<()> {
        let mut file = Cursor::new(Vec::new());
        let mut encoder = TiffEncoder::new(&mut file)?;
        let mut dir = encoder.image_directory()?;
        dir.write_tag(Tag::ImageWidth, 512u32)?;
        dir.write_tag(Tag::ImageLength, 384u32)?;
        dir.write_tag(Tag::BitsPerSample, &[8u16; 3][..])?;
        dir.write_tag(Tag::SamplesPerPixel, 3u16)?;
        dir.write_tag(Tag::Compression, 1u16)?;
        dir.write_tag(Tag::PhotometricInterpretation, 2u16)?;
        dir.write_tag(Tag::TileWidth, 128u32)?;
        dir.write_tag(Tag::TileLength, 128u32)?;
        const TILE: usize = 128 * 128 * 3;
        let mut offsets = Vec::new();
        for n in 0..12u8 {
            offsets.push(u32::try_from(dir.write_data(vec![n; TILE].as_slice())?)?);
        }
        dir.write_tag(Tag::TileOffsets, offsets.as_slice())?;
        dir.write_tag(Tag::TileByteCounts, &[TILE as u32; 12][..])?;
        dir.finish()?;
        let mut input = Counted { file, read: 0 };
        for (x, y, count) in [(301, 140, 1), (126, 370, 2), (252, 251, 4)] {
            input.rewind()?;
            input.read = 0;
            let area = Region {
                x,
                y,
                width: 9,
                height: 9,
            };
            let patch = scan(&mut input, area, Transform::default(), &Cancel::default())?;
            for (dx, dy, pixel) in patch.buffer().enumerate_pixels() {
                let value = (4 * ((y + dy) / 128) + (x + dx) / 128) as u8;
                assert_eq!(pixel.0, [value, value, value, 255]);
            }
            assert!(
                (count * TILE..=count * TILE + 4096).contains(&input.read),
                "{} bytes read",
                input.read
            );
        }
        Ok(())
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
