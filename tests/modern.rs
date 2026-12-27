use lumaview::{
    catalog::Catalog,
    decode::{self, Format, Request},
};
use std::{fs, path::Path};

#[test]
fn reads_independently_encoded_stills_for_enabled_codecs() -> anyhow::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let files = Catalog::scan(&root, None, |_| true)?;
    let samples = [
        ("tiles.avif", Format::Avif),
        #[cfg(feature = "heic")]
        ("tiles.heic", Format::Heic),
    ];
    assert_eq!(files.len(), samples.len());
    for (name, format) in samples {
        let path = root.join(name);
        let raw = fs::read(&path)?;
        for edge in [32, 100] {
            let decoded = decode::load_for(
                &path,
                &Request {
                    edge,
                    ..Default::default()
                },
            )?;
            assert_eq!(decoded.dimensions, (64, 48));
            assert_eq!(decoded.format, format);
            let pixels = decoded.frames[0].buffer();
            assert_eq!(pixels.width(), edge.min(64));
            let [b, g, r, a] = pixels.get_pixel(2, 2).0;
            assert!(
                r > 140 && g < 90 && b < 90 && a == 255,
                "{name}: {r},{g},{b},{a}"
            );
            let [b, g, r, a] = pixels.get_pixel(pixels.width() - 3, 2).0;
            assert!(
                r < 55 && g > 75 && b > 120 && a == 255,
                "{name}: {r},{g},{b},{a}"
            );
        }
        assert_eq!(raw, fs::read(path)?);
    }
    Ok(())
}

#[cfg(not(feature = "heic"))]
#[test]
fn heic_is_reported_as_disabled_even_with_an_avif_extension() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("renamed.avif");
    let original = include_bytes!("fixtures/tiles.heic");
    fs::write(&path, original)?;
    let error = decode::load(&path)
        .err()
        .expect("HEVC decoder must be absent");
    assert_eq!(
        error.to_string(),
        "HEIC decoding is not enabled in this build"
    );
    assert_eq!(fs::read(path)?, original);
    Ok(())
}

#[test]
fn svg_scales_cleanly_and_never_reads_external_images() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let local = root.path().join("private.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([255, 255, 0, 255])).save(&local)?;
    let path = root.path().join("illustration.SVG");
    let file_url = format!(
        "file:///{}",
        local
            .to_string_lossy()
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    fs::write(
        &path,
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40">
        <image href="{file_url}" width="80" height="40"/>
        <rect fill="#ff0000" fill-opacity="0.5" width="40" height="40"/>
    </svg>"##
        ),
    )?;
    let result = decode::load_for(
        &path,
        &Request {
            edge: 320,
            ..Default::default()
        },
    )?;
    assert_eq!(result.format, Format::Svg);
    assert_eq!(result.dimensions, (80, 40));
    let pixels = result.frames[0].buffer();
    assert_eq!(pixels.dimensions(), (320, 160));
    let [b, g, r, a] = pixels.get_pixel(20, 20).0;
    assert_eq!([r, g, b], [255, 0, 0]);
    assert!(a.abs_diff(128) <= 1);
    assert_eq!(pixels.get_pixel(210, 30).0, [0, 0, 0, 0]);
    Ok(())
}

#[test]
fn vector_layers_reduce_the_document_limit_and_reject_excessive_nesting() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let path = root.path().join("composite.svg");
    let svg = |content: &str| {
        format!("<svg xmlns='http://www.w3.org/2000/svg' width='80' height='80'>{content}</svg>")
    };
    let tags = "<feOffset dx='0' dy='0'/>".repeat(18);
    let effects = svg(&format!(
        "<defs><filter id='test'>{tags}</filter></defs>\
        <rect width='80' height='80' fill='red' filter='url(#test)'/>"
    ));
    fs::write(&path, effects)?;
    let decoded = decode::load_for(&path, &Request::fit([96, 96]))?;
    assert!(matches!(
        decoded.scaling,
        decode::Scaling::Vector { max_edge: 96..2048 }
    ));
    assert_eq!(decoded.frames[0].buffer().dimensions(), (96, 96));
    assert_eq!(
        decoded.frames[0].buffer().get_pixel(45, 45).0,
        [0, 0, 255, 255]
    );

    let groups = |depth: usize| {
        svg(&format!(
            "{}<rect width='80' height='80'/>{}",
            "<g>".repeat(depth),
            "</g>".repeat(depth)
        ))
    };
    assert!(decode::render_vector(&groups(12), 96).is_ok());
    assert!(decode::render_vector(&groups(100), 96).is_err());
    assert!(decode::render_vector(&svg(&" ".repeat(4 * 1024 * 1024)), 96).is_err());
    Ok(())
}

#[test]
fn rejects_invalid_containers_and_xml_without_panicking() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    for content in [
        "<not-svg/>",
        "<!DOCTYPE svg><svg width='4' height='4'/>",
        "<svg",
        "0000ftypheic",
    ] {
        let path = root.path().join("input.svg");
        fs::write(&path, content)?;
        assert!(decode::load(&path).is_err());
    }
    Ok(())
}
