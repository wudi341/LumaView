use anyhow::Result;
use image::ImageFormat;
use lumaview::{
    catalog::Catalog,
    decode::{self, Format, Request},
};
use std::{fs, path::Path};

#[test]
fn animated_png_webp_and_gif_preserve_timing_and_check_frame_budgets() -> Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/animated");
    assert_eq!(Catalog::scan(&folder, None, |_| true)?.len(), 3);
    for (filename, format) in [
        ("rgb.apng", ImageFormat::Png),
        ("rgb.gif", ImageFormat::Gif),
        ("rgb.webp", ImageFormat::WebP),
    ] {
        let path = folder.join(filename);
        let bytes = fs::read(&path)?;
        let decoded = decode::load(&path)?;
        assert_eq!(decoded.format, Format::Raster(format));
        assert_eq!(decoded.dimensions, (64, 48));
        assert_eq!(decoded.frames.len(), 3, "{filename}");
        for (index, frame) in decoded.frames.iter().enumerate() {
            let [b, g, r, a] = frame.buffer().get_pixel(14, 7).0;
            assert_eq!(a, 255);
            for (channel, value) in [r, g, b].into_iter().enumerate() {
                assert!(if channel == index {
                    value > 245
                } else {
                    value < 10
                });
            }
            assert_eq!(std::time::Duration::from(frame.delay()).as_millis(), 200);
        }
        let limited = Request {
            preload_budget: Some(64 * 48 * 4),
            ..Default::default()
        };
        assert!(decode::load_for(&path, &limited).is_err());
        let thumb = decode::load_for(
            &path,
            &Request {
                first_frame: true,
                ..limited
            },
        )?;
        assert_eq!(thumb.frames.len(), 1);
        assert_eq!(thumb.frames[0].buffer(), decoded.frames[0].buffer());
        assert_eq!(fs::read(path)?, bytes);
    }
    Ok(())
}
