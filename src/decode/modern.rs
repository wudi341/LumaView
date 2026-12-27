use super::{Decoded, Format, MIB, Request, Scaling, check_size};
use anyhow::{Context, Result, ensure};
use image::{Frame, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::{
    io::{Read, Seek},
    sync::{Arc, LazyLock},
};

const SVG_BYTES: u64 = 4 * MIB;
const SVG_DEPTH: usize = 96;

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
        metadata: None,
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
    #[cfg(not(feature = "heic"))]
    ensure!(
        !matches!(info.kind, heifer::FileKind::Heic)
            && !matches!(&info.item_type.0, b"hvc1" | b"hev1"),
        "HEIC decoding is not enabled in this build"
    );
    check_size(info.width, info.height, request)?;
    let edge = request.output_edge(info.width, info.height);
    let budget = request.raster_budget();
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
    ensure!(file_bytes <= SVG_BYTES, "SVG exceeds 4 MiB");
    let mut text = String::new();
    input
        .take(SVG_BYTES + 1)
        .read_to_string(&mut text)
        .context("Invalid UTF-8 SVG")?;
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

/// Estimate peak simultaneous layer area in units of the squared output
/// edge. Siblings render in sequence, while a parent layer stays alive.
/// resvg retains intermediate filter results until the filter completes.
fn layer_weight(group: &usvg::Group, edge: f64, depth: usize, left: &mut usize) -> Result<f64> {
    ensure!(depth < SVG_DEPTH, "SVG nesting exceeds safe limits");
    *left = left
        .checked_sub(group.children().len() + 1)
        .context("SVG expansion exceeds safe limits")?;
    let mut child_peak = 0.0_f64;
    for node in group.children() {
        if let usvg::Node::Group(child) = node {
            child_peak = child_peak.max(layer_weight(child, edge, depth + 1, left)?);
        }
        let mut result = Ok(());
        node.subroots(|subtree| {
            if result.is_ok() {
                result = layer_weight(subtree, edge, depth + 1, left)
                    .map(|extra| child_peak = child_peak.max(extra));
            }
        });
        result?;
    }
    if !group.should_isolate() {
        return Ok(child_peak);
    }
    let rect = group.abs_layer_bounding_box();
    let area = (f64::from(rect.width()) / edge) * (f64::from(rect.height()) / edge);
    ensure!(area.is_finite(), "SVG dimensions exceed safe limits");
    let layer = area.clamp(0.01, 25.);
    let intermediates = group
        .filters()
        .iter()
        .map(|filter| filter.primitives().len() + 3)
        .max()
        .unwrap_or(0);
    let masks = usize::from(group.mask().is_some()) + usize::from(group.clip_path().is_some());
    Ok(layer + child_peak.max(layer * intermediates.max(masks) as f64))
}

fn vector_limit(tree: &usvg::Tree, filter_elements: bool) -> Result<u32> {
    let size = tree.size();
    let edge = f64::from(size.width().max(size.height()));
    let mut remaining = 128_000;
    let weight = 1. + layer_weight(tree.root(), edge, 0, &mut remaining)?;
    let normal = if filter_elements || !tree.filters().is_empty() {
        2048
    } else {
        4096
    };
    let affordable = (super::MAX_OUTPUT_BYTES as f64 / 4. / weight)
        .sqrt()
        .floor() as u32;
    ensure!(affordable >= 64, "SVG layers exceed safe limits");
    Ok(normal.min(affordable))
}

fn render(text: &str, request: &Request) -> Result<VectorImage> {
    ensure!(text.len() <= SVG_BYTES as usize, "SVG exceeds 4 MiB");
    request.cancel.check()?;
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
    let mut fonts_needed = false;
    let mut filters = false;
    for node in document.descendants().filter(|n| n.is_element()) {
        ensure!(
            node.ancestors().nth(SVG_DEPTH).is_none(),
            "SVG nesting exceeds safe limits"
        );
        fonts_needed |= node.tag_name().name() == "text";
        filters |= node.tag_name().name() == "filter";
    }
    request.cancel.check()?;
    let mut options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    if fonts_needed {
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
    request.cancel.check()?;
    let limit = vector_limit(&tree, filters)?;
    let scale = request.edge.clamp(1, limit) as f32 / w.max(h);
    ensure!(
        scale.is_finite() && scale > 0.,
        "SVG dimensions exceed safe limits"
    );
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
