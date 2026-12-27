//! Native texture samples and independent scale changes in GPUI's test API.
use super::{Preferences, Session, Zoom, wait};
use crate::viewer::{PAGING_INTERVAL, preload::Paging};
use anyhow::{Result, ensure};
use std::{path::PathBuf, time::Duration};

impl Session<'_> {
    /// Start with two different sizes. The first 8K file is loaded during a
    /// burst, and the next is an untouched, uniquely marked green-center JPEG.
    pub(super) async fn resume_after_pause(&mut self, folder: PathBuf) -> Result<()> {
        let actual = self.handle.update(self.cx, |viewer, window, cx| {
            let actual = window.scale_factor();
            window.set_scale_factor(2.);
            Preferences::edit(cx, |p| {
                p.prefetch = true;
                p.wrap = false;
            });
            viewer.open(folder, window, cx);
            actual
        })?;
        self.check("six-image navigation folder", |v| {
            v.catalog.len() == 6 && v.catalog.index() == 0
        })
        .await?;
        self.key("right")?;
        self.check("initial single step", |v| {
            v.catalog.index() == 1 && v.paging == Paging::Idle
        })
        .await?;
        self.key("right")?;
        self.check("directional JPEG prefetch", |v| {
            v.catalog.index() == 2
                && v.paging == Paging::Rapid
                && v.jobs
                    .warm
                    .as_ref()
                    .is_some_and(|warm| v.catalog.at(3).is_some_and(|path| warm.can_resume(path)))
        })
        .await?;
        let target = self
            .handle
            .update(self.cx, |viewer, window, _| {
                viewer
                    .space(window)
                    .map(|s| viewer.view.place(s).physical_edge(s.dpi))
            })?
            .ok_or_else(|| anyhow::anyhow!("Missing 8K fit geometry"))?;
        ensure!(
            (1025..=2048).contains(&target),
            "Unexpected test viewport {target}"
        );
        self.cx
            .background_executor()
            .timer(PAGING_INTERVAL + Duration::from_millis(250))
            .await;
        self.key("right")?;
        let handle = self.handle;
        let edge = wait(self.cx, "resumed preview", |cx| {
            let viewer = handle.read(cx).ok()?;
            if viewer.jobs.load.is_some() || viewer.catalog.index() != 3 {
                return None;
            }
            let pixels = &viewer.display.as_ref()?.pixels;
            let (w, h): (u32, u32) = (pixels.size(0).width.into(), pixels.size(0).height.into());
            let green = pixels
                .as_bytes(0)?
                .get(((h / 2 * w + w / 2) * 4 + 1) as usize)?;
            (viewer.paging == Paging::Resumed && *green > 150).then_some(w)
        })
        .await?;
        ensure!(edge == 1024, "Expected the staged preview, received {edge}");
        self.check("full fit after resuming", |v| {
            v.jobs.refine.is_none()
                && v.display
                    .as_ref()
                    .is_some_and(|d| u32::from(d.pixels.size(0).width) >= target)
        })
        .await?;
        self.key("right")?;
        self.check("slow step uses full fit", |v| {
            v.catalog.index() == 4
                && v.paging == Paging::Idle
                && v.display
                    .as_ref()
                    .is_some_and(|d| u32::from(d.pixels.size(0).width) >= target)
        })
        .await?;
        self.handle
            .update(self.cx, |_, window, _| window.set_scale_factor(actual))?;
        println!(
            "Verified warm resume and return to single steps, {edge}px preview, {target}px fit target"
        );
        Ok(())
    }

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
