//! Native texture samples and independent scale changes in GPUI's test API.
use super::{Preferences, Session, Zoom};
use anyhow::{Result, ensure};
use std::path::PathBuf;

impl Session<'_> {
    fn sample_lines(&mut self, sharp: bool) -> Result<()> {
        if !cfg!(any(target_os = "macos", target_os = "windows")) {
            return Ok(());
        }
        let image = self
            .handle
            .update(self.cx, |_, window, _| window.render_to_image())??;
        let (w, h) = image.dimensions();
        ensure!(w >= 700 && h >= 64, "Small readback surface {w}x{h}");
        // measure places a high-contrast, single-pixel stripe pattern
        // 256 pixels right of the image center in the 8192x5462 JPEG.
        let crop = image::imageops::crop_imm(&image, w / 2 + 270, h / 2 - 16, 64, 32);
        let patch = crop.to_image();
        let mut difference = 0u32;
        for x in 1..patch.width() {
            let green = |x| patch.get_pixel(x, 16).0[1];
            difference += u32::from(green(x).abs_diff(green(x - 1)));
        }
        let average = difference / (patch.width() - 1);
        let label = if sharp { "detail" } else { "fit" };
        if let Some(folder) = std::env::var_os("LUMAVIEW_FRAME_DIR") {
            let file = std::fs::File::create_new(
                PathBuf::from(folder).join(format!("{label}-strip.png")),
            )?;
            patch.write_to(&mut std::io::BufWriter::new(file), image::ImageFormat::Png)?;
        }
        ensure!(
            if sharp { average > 130 } else { average < 85 },
            "Unexpected {label} contrast {average} at {w}x{h}"
        );
        println!("Verified 8192 JPEG {label} strip on {w}x{h}, mean adjacent difference {average}");
        Ok(())
    }

    pub(super) async fn large_detail(&mut self, photo: PathBuf) -> Result<()> {
        self.handle.update(self.cx, |viewer, window, cx| {
            Preferences::edit(cx, |p| p.prefetch = false);
            viewer.open(photo.clone(), window, cx);
        })?;
        self.check("8192 JPEG opened", |v| {
            v.path.as_ref() == Some(&photo)
                && v.display
                    .as_ref()
                    .is_some_and(|d| d.dimensions() == (8192, 5462))
        })
        .await?;
        self.sample_lines(false)?;
        self.key("1")?;
        self.check("visible original pixel crop", |v| {
            v.view.zoom == Zoom::Scale(1.) && v.display.as_ref().is_some_and(|d| d.detail.is_some())
        })
        .await?;
        self.sample_lines(true)?;
        self.key("0")?;
        self.check("return to fit", |v| {
            v.view.zoom == Zoom::Fit && v.display.as_ref().is_some_and(|d| d.detail.is_none())
        })
        .await?;

        // This changes the scale seen by the view only. Deliberately use
        // the renderer readbacks above at the system's native scale.
        let (actual, target) = self.handle.update(self.cx, |viewer, window, cx| {
            let actual = window.scale_factor();
            for scale in [1., 1.25, 1.5, 1.75, 2.] {
                window.set_scale_factor(scale);
                viewer.refine(window, cx);
            }
            let target = viewer
                .space(window)
                .map(|s| viewer.view.place(s).physical_edge(s.dpi));
            (actual, target)
        })?;
        let target = target.ok_or_else(|| anyhow::anyhow!("Missing fit target"))?;
        self.check("simulated scale changes to 2x", |v| {
            v.jobs.refine.is_none()
                && v.display
                    .as_ref()
                    .is_some_and(|d| u32::from(d.pixels.size(0).width) >= target)
        })
        .await?;
        self.handle.update(self.cx, |viewer, window, cx| {
            window.set_scale_factor(actual);
            viewer.refine(window, cx);
        })?;
        self.check("system scale restored", |v| {
            v.view.zoom == Zoom::Fit && v.jobs.refine.is_none()
        })
        .await?;
        println!("Verified GPUI scale override, native scale {actual}, 2x target {target}px");
        Ok(())
    }
}
