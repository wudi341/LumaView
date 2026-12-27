//! Native texture samples and independent scale changes in GPUI's test API.
use super::{Preferences, Session, Zoom, wait};
use crate::viewer::{PAGING_INTERVAL, preload::Paging};
use anyhow::{Context as _, Result, ensure};
use std::{path::PathBuf, sync::Arc, time::Duration};

impl Session<'_> {
    /// Row previews are exactly the requested width. With the 2× scale
    /// override, an exact fit must not schedule another full PNG read.
    pub(super) async fn stable_png_fit(&mut self, photo: PathBuf) -> Result<()> {
        let (actual, expected) = self.handle.update(self.cx, |viewer, window, cx| {
            let actual = window.scale_factor();
            window.set_scale_factor(2.);
            let request = lumaview::decode::Request::fit(crate::viewer::loader::viewport(window));
            viewer.open(photo.clone(), window, cx);
            (actual, request.output_edge(3840, 2160))
        })?;
        self.check("4K PNG initial fit", |v| {
            v.path.as_ref() == Some(&photo)
                && v.display
                    .as_ref()
                    .is_some_and(|d| d.dimensions() == (3840, 2160))
        })
        .await?;
        let initial = self
            .handle
            .read_with(self.cx, |v, _| v.display.as_ref().map(|d| d.pixels.clone()))?
            .context("Missing PNG fit texture")?;
        ensure!(
            u32::from(initial.size(0).width) == expected,
            "Wrong initial PNG width"
        );
        self.cx
            .background_executor()
            .timer(Duration::from_millis(500))
            .await;
        let unchanged = self.handle.update(self.cx, |viewer, window, _| {
            let stable = viewer.jobs.refine.is_none()
                && viewer
                    .display
                    .as_ref()
                    .is_some_and(|d| Arc::ptr_eq(&d.pixels, &initial));
            window.set_scale_factor(actual);
            stable
        })?;
        ensure!(
            unchanged,
            "An exact fit requested a redundant PNG refinement"
        );
        println!("Verified stable 4K PNG texture at {expected}px with a 2x view scale");
        Ok(())
    }

    /// At 2× verify the actual submitted bytes after a burst. Compare with
    /// an uncached direct open of the same file at the same physical size.
    pub(super) async fn compact_fit(&mut self, folder: PathBuf) -> Result<()> {
        let selected = folder.join("photo2.jpg");
        let actual = self.handle.update(self.cx, |viewer, window, cx| {
            let actual = window.scale_factor();
            window.set_scale_factor(2.);
            // An already warmed full-fit image would bypass the preview.
            Preferences::edit(cx, |prefs| {
                prefs.prefetch = false;
                prefs.wrap = false;
            });
            viewer.open(folder, window, cx);
            actual
        })?;
        self.check("mixed 4K and 1080p folder", |v| {
            v.catalog.len() == 5 && v.catalog.index() == 0 && v.display.is_some()
        })
        .await?;
        let target = self
            .handle
            .update(self.cx, |v, w, _| {
                v.space(w).map(|s| v.view.place(s).physical_edge(s.dpi))
            })?
            .context("Missing 4K fit target")?;
        self.key("right")?;
        self.check("4K first step at fit", |v| {
            v.catalog.index() == 1
                && v.display.as_ref().is_some_and(|d| {
                    d.dimensions() == (3840, 2160) && u32::from(d.pixels.size(0).width) >= target
                })
        })
        .await?;
        self.key("right")?;
        let handle = self.handle;
        let small = wait(self.cx, "1080p between 4K photos", |cx| {
            let v = handle.read(cx).ok()?;
            let d = v.display.as_ref()?;
            (v.catalog.index() == 2
                && v.jobs.load.is_none()
                && d.dimensions() == (1920, 1080)
                && v.paging == Paging::Rapid)
                .then_some((u32::from(d.pixels.size(0).width), v.jobs.refine.is_some()))
        })
        .await?;
        ensure!(
            small == (1920, false),
            "1080p texture width {} with refinement pending = {}",
            small.0,
            small.1
        );
        println!("Verified full 1080p between 4K photos without refinement");
        self.cx
            .update(|cx| Preferences::edit(cx, |p| p.prefetch = true));
        let dual = std::thread::available_parallelism().is_ok_and(|n| n.get() >= 2);
        wait(self.cx, "mixed-resolution prefetch", |cx| {
            let v = handle.read(cx).ok()?;
            let warm = v.jobs.warm.as_ref()?;
            (warm.can_resume(&selected) && (!dual || warm.can_resume(v.catalog.at(4)?)))
                .then_some(())
        })
        .await?;
        self.key("right")?;
        let preview = wait(self.cx, "4K preview", |cx| {
            let v = handle.read(cx).ok()?;
            let d = v.display.as_ref()?;
            (v.path.as_ref() == Some(&selected)
                && v.jobs.load.is_none()
                && v.paging == Paging::Rapid)
                .then_some(u32::from(d.pixels.size(0).width))
        })
        .await?;
        ensure!(
            preview < target,
            "Expected reduced 4K preview, got {preview} for {target}"
        );
        self.check("4K fit after a pause", |v| {
            v.jobs.refine.is_none()
                && v.display
                    .as_ref()
                    .is_some_and(|d| u32::from(d.pixels.size(0).width) >= target)
                && v.jobs
                    .warm
                    .as_ref()
                    .is_some_and(|warm| v.catalog.at(4).is_some_and(|path| warm.can_resume(path)))
        })
        .await?;
        let settled = handle
            .read_with(self.cx, |v, _| v.display.as_ref().map(|d| d.pixels.clone()))?
            .context("Missing settled 4K pixels")?;
        self.key("right")?;
        wait(self.cx, "4K resume", |cx| {
            let v = handle.read(cx).ok()?;
            let d = v.display.as_ref()?;
            (v.catalog.index() == 4
                && v.jobs.load.is_none()
                && v.paging == Paging::Resumed
                && u32::from(d.pixels.size(0).width) == preview)
                .then_some(())
        })
        .await?;
        self.check("4K fit after using a preloaded preview", |v| {
            v.catalog.index() == 4
                && v.jobs.refine.is_none()
                && v.display
                    .as_ref()
                    .is_some_and(|d| u32::from(d.pixels.size(0).width) >= target)
        })
        .await?;
        handle.update(self.cx, |v, window, cx| {
            crate::viewer::loader::invalidate(&selected);
            v.open(selected.clone(), window, cx);
        })?;
        self.check("4K direct open", |v| {
            v.path.as_ref() == Some(&selected) && v.jobs.refine.is_none() && v.display.is_some()
        })
        .await?;
        let direct = handle
            .update(self.cx, |v, window, _| {
                window.set_scale_factor(actual);
                v.display.as_ref().map(|d| d.pixels.clone())
            })?
            .context("Missing direct 4K pixels")?;
        ensure!(
            !Arc::ptr_eq(&direct, &settled)
                && direct.size(0) == settled.size(0)
                && direct.as_bytes(0).is_some()
                && direct.as_bytes(0) == settled.as_bytes(0),
            "Settled 4K fit differs from an independent decode"
        );
        println!("Verified 4K fit matches a fresh decode, {preview}px preview, {target}px target");
        Ok(())
    }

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
