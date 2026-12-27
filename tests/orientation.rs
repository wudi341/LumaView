//! A rotated preview must sample the same sensor pixels as the upright preview.
use anyhow::Result;
use image::{ExtendedColorType, ImageEncoder, codecs::webp::WebPEncoder, metadata::Orientation};
use lumaview::{
    decode::{self, Request},
    transform::Transform,
};
use std::io::Cursor;
use tiff::{
    encoder::{TiffEncoder, colortype},
    tags::Tag,
};

const WIDTH: u32 = 95;
const HEIGHT: u32 = 63;

fn webp(tag: u8) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut writer = WebPEncoder::new_lossless(&mut bytes);
    writer.set_exif_metadata(vec![
        73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1, 0, 0, 0, tag, 0, 0, 0, 0, 0, 0, 0,
    ])?;
    let image = image::RgbaImage::from_fn(WIDTH, HEIGHT, |x, y| {
        image::Rgba([x as u8, y as u8, (x * y) as u8, 20 + ((x + y) % 200) as u8])
    });
    writer.write_image(&image, WIDTH, HEIGHT, ExtendedColorType::Rgba8)?;
    Ok(bytes)
}

fn tiff(tag: u8) -> Result<Vec<u8>> {
    let mut data = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut data)?;
    let mut image = encoder.new_image::<colortype::RGB16>(WIDTH, HEIGHT)?;
    image
        .encoder()
        .write_tag(Tag::Orientation, u16::from(tag))?;
    let rgb: Vec<u16> = (0..WIDTH * HEIGHT)
        .flat_map(|n| [n as u16, (n * 123) as u16, (n * 137) as u16])
        .collect();
    image.write_data(&rgb)?;
    Ok(data.into_inner())
}

fn verify(ext: &str, encode: fn(u8) -> Result<Vec<u8>>) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join(format!("test.{ext}"));
    std::fs::write(&file, encode(1)?)?;
    let upright = decode::load(&file)?;
    let fit = decode::load_for(&file, &Request::fit([17, 13]))?;
    assert_eq!(upright.dimensions, (WIDTH, HEIGHT));
    assert_eq!(fit.frames[0].buffer().dimensions(), (17, 11));
    for tag in 1..=8 {
        let op = Transform::from(Orientation::from_exif(tag).expect("EXIF orientation"));
        let bytes = encode(tag)?;
        std::fs::write(&file, &bytes)?;
        let (w, h) = op.dimensions((17, 13));
        for (expected, request) in [(&upright, Request::default()), (&fit, Request::fit([w, h]))] {
            let source = expected.frames[0].buffer();
            let reference = op
                .apply(source, source.width(), source.height())
                .expect("valid pixels");
            let actual = decode::load_for(&file, &request)?;
            assert_eq!(actual.dimensions, op.dimensions((WIDTH, HEIGHT)));
            assert_eq!(
                actual.frames[0].buffer().dimensions(),
                reference.dimensions()
            );
            assert!(
                actual.frames[0].buffer() == &reference,
                "orientation {tag} in {ext}, viewport {:?}",
                request.viewport
            );
        }
        let mut speculative = Request::fit([w, h]);
        speculative.preload_budget = Some(17 * 11 * 4 - 1);
        assert!(decode::load_for(&file, &speculative).is_err());
        assert_eq!(std::fs::read(&file)?, bytes);
    }
    Ok(())
}

#[test]
fn lossless_webp_keeps_alpha_and_orientation_at_fit_and_original_size() -> Result<()> {
    verify("webp", webp)
}

#[test]
fn sixteen_bit_tiff_has_the_same_sample_grid_after_every_exif_transform() -> Result<()> {
    verify("tiff", tiff)
}
