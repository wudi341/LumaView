use super::{Decoded, Format, MAX_BUFFER_BYTES, MIB, Request, Scaling, check_size};
use anyhow::{Context, Result, ensure};
use image::{Frame, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::{
    io::{Read, Seek},
    sync::{Arc, LazyLock},
};

fn finished(
    mut pixels: RgbaImage,
    dimensions: (u32, u32),
    format: Format,
    file_bytes: u64,
    scaling: Scaling,
) -> Decoded {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Decoded {
        frames: vec![Frame::new(pixels)],
        dimensions,
        format,
        color: super::ColorStatus::Default,
        scaling,
        file_bytes,
    }
}

pub(super) fn heif(
    mut input: impl Read + Seek,
    file_bytes: u64,
    request: &Request,
) -> Result<Decoded> {
    let info = heifer::read_info_reader(&mut input).context("Invalid HEIF header")?;
    check_size(info.width, info.height, request)?;
    let edge = request.output_edge(info.width, info.height);
    let budget = if request.speculative() {
        128 * MIB
    } else {
        MAX_BUFFER_BYTES
    };
    let options = heifer::Options::new()
        .with_max_threads(1)
        .with_max_pixels(budget / 4)
        .with_max_memory_bytes(budget)
        .with_fallback_to_coded_color(true);
    let preview = heifer::PreviewOptions::new(edge, edge)
        .with_decode_options(options)
        .with_max_canvas_pixels(budget / 4);
    input.rewind()?;
    let decoded =
        heifer::decode_reader_preview_rgba8_with_control(input, &preview, &request.cancel.0)
            .context("Unsupported or damaged HEIF image")?;
    request.cancel.check()?;
    let format = match info.kind {
        heifer::FileKind::Avif => Format::Avif,
        heifer::FileKind::Heic => Format::Heic,
        _ if &info.item_type.0 == b"av01" => Format::Avif,
        _ => Format::Heif,
    };
    let pixels = RgbaImage::from_raw(decoded.width, decoded.height, decoded.data)
        .context("Bad HEIF dimensions")?;
    Ok(finished(
        pixels,
        (info.width, info.height),
        format,
        file_bytes,
        Scaling::Raster,
    ))
}

pub(super) fn svg(input: impl Read, file_bytes: u64, request: &Request) -> Result<Decoded> {
    const LIMIT: u64 = 4 * MIB;
    ensure!(file_bytes <= LIMIT, "SVG exceeds 4 MiB");
    let mut text = String::new();
    input
        .take(LIMIT + 1)
        .read_to_string(&mut text)
        .context("Invalid UTF-8 SVG")?;
    ensure!(text.len() <= LIMIT as usize, "SVG exceeds 4 MiB");
    request.cancel.check()?;
    let image = render(&text, request)?;
    request.cancel.check()?;
    Ok(finished(
        image.pixels,
        image.dimensions,
        Format::Svg,
        file_bytes,
        Scaling::Vector {
            max_edge: image.limit,
        },
    ))
}

/// Render a standalone SVG without file, data or network image resolvers.
/// The returned pixels are straight-alpha RGBA; the viewer swizzles once.
pub fn render_vector(text: &str, max_edge: u32) -> Result<(RgbaImage, (u32, u32))> {
    let image = render(
        text,
        &Request {
            edge: max_edge,
            ..Default::default()
        },
    )?;
    Ok((image.pixels, image.dimensions))
}

struct VectorImage {
    pixels: RgbaImage,
    dimensions: (u32, u32),
    limit: u32,
}

fn render(text: &str, request: &Request) -> Result<VectorImage> {
    let document = usvg::roxmltree::Document::parse_with_options(
        text,
        usvg::roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 64_000,
            ..Default::default()
        },
    )
    .context("Invalid SVG document")?;
    ensure!(
        document.root_element().tag_name().name() == "svg",
        "Expected an SVG root"
    );
    let mut options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    if document
        .descendants()
        .any(|node| node.tag_name().name() == "text")
    {
        static FONTS: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
            let mut fonts = usvg::fontdb::Database::new();
            fonts.load_system_fonts();
            Arc::new(fonts)
        });
        options.fontdb = FONTS.clone();
    }
    let tree = usvg::Tree::from_xmltree(&document, &options).context("Invalid SVG graphics")?;
    let size = tree.size();
    let (w, h) = (size.width(), size.height());
    ensure!(
        w.is_finite() && h.is_finite() && w.max(h) <= 65535. && w.min(h) > 0.,
        "SVG dimensions exceed safe limits"
    );
    let limit = if document
        .descendants()
        .any(|node| node.tag_name().name() == "filter")
    {
        2048
    } else {
        4096
    };
    let scale = request.edge.clamp(1, limit) as f32 / w.max(h);
    let width = (w * scale).round().max(1.) as u32;
    let height = (h * scale).round().max(1.) as u32;
    request.require_pixels(width, height)?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).context("Bad SVG dimensions")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba =
        RgbaImage::from_raw(width, height, pixmap.take_demultiplied()).context("Bad SVG pixels")?;
    Ok(VectorImage {
        pixels: rgba,
        dimensions: (w.round().max(1.) as u32, h.round().max(1.) as u32),
        limit,
    })
}
