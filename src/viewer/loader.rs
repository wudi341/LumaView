//! Shared decoded-byte cache. A cooperative gate serializes memory-heavy
//! decodes and transformations. Cache hits never wait for a running decode.
use super::{Displayed, Photo, Viewer};
use crate::preferences::Preferences;
use anyhow::{Context as _, Result, ensure};
use gpui::{Context, RenderImage, Task, Window, prelude::*};
use image::Frame;
use lumaview::region::Region;
use lumaview::{
    cache::Cache,
    catalog::Step,
    decode::{self, Cancel, Request},
    transform::Transform,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, SystemTime},
};

const MIB: usize = 1024 * 1024;
const DEFAULT_BUDGET: usize = 192 * MIB;
const MAX_ENTRIES: usize = 96;

pub(super) struct Job {
    pub(super) _completion: Task<()>,
    pub(super) cancel: Cancel,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    size: u64,
    modified: Option<SystemTime>,
}

impl Stamp {
    fn read(path: &Path) -> Result<Self> {
        let meta = fs::metadata(path).context("Cannot access this file")?;
        Ok(Self {
            size: meta.len(),
            modified: meta.modified().ok(),
        })
    }
}

struct Entry {
    photo: Photo,
    stamp: Stamp,
}
type Photos = Cache<PathBuf, Entry>;
static CACHE: LazyLock<Mutex<Photos>> =
    LazyLock::new(|| Mutex::new(Cache::new(DEFAULT_BUDGET, MAX_ENTRIES)));
static WORK: async_lock::Mutex<()> = async_lock::Mutex::new(());

fn cache() -> std::sync::MutexGuard<'static, Photos> {
    CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(super) fn invalidate(path: &Path) {
    cache().remove(&path.to_owned());
}

impl Photo {
    fn decoded_bytes(&self) -> usize {
        (0..self.base.frame_count())
            .filter_map(|index| self.base.as_bytes(index))
            .map(<[u8]>::len)
            .sum()
    }

    fn covers(&self, request: &Request) -> bool {
        let size = self.base.size(0);
        let (w, h) = self.dimensions;
        let edge = if self.format == decode::Format::Svg {
            request.edge.min(4096)
        } else {
            request.output_edge(w, h)
        };
        u32::from(size.width).max(size.height.into()) >= edge
    }

    pub(super) async fn transformed(
        &self,
        op: Transform,
        cancel: &Cancel,
    ) -> Option<Arc<RenderImage>> {
        if op == Transform::default() {
            return Some(self.base.clone());
        }
        let _permit = WORK.lock().await;
        let base = &self.base;
        let mut frames = Vec::with_capacity(base.frame_count());
        for index in 0..base.frame_count() {
            if cancel.is_cancelled() {
                return None;
            }
            let size = base.size(index);
            let changed = op.apply(base.as_bytes(index)?, size.width.into(), size.height.into())?;
            frames.push(Frame::from_parts(changed, 0, 0, base.delay(index)));
        }
        Some(Arc::new(RenderImage::new(frames)))
    }
}

fn hit(path: &PathBuf, stamp: Stamp, request: &Request) -> Option<Photo> {
    cache()
        .get(path)
        .filter(|entry| entry.stamp == stamp && entry.photo.covers(request))
        .map(|entry| entry.photo.clone())
}

async fn fetch(path: PathBuf, request: &Request) -> Result<Photo> {
    request.cancel.check()?;
    let stamp = Stamp::read(&path)?;
    if let Some(photo) = hit(&path, stamp, request) {
        return Ok(photo);
    }
    if request.speculative {
        ensure!(stamp.size <= 32 * MIB as u64, "Large file deferred");
    }
    let _permit = WORK.lock().await;
    request.cancel.check()?;
    // A previous requester may have completed while we waited for the gate.
    if let Some(photo) = hit(&path, stamp, request) {
        return Ok(photo);
    }
    let decoded = decode::load_for(&path, request)?;
    request.cancel.check()?;
    let photo = Photo::from(decoded);
    let bytes = photo.decoded_bytes();
    if Stamp::read(&path)? == stamp {
        let mut cache = cache();
        if !request.speculative || bytes <= cache.budget() / 3 {
            cache.put(
                path,
                Entry {
                    photo: photo.clone(),
                    stamp,
                },
                bytes,
            );
        }
    }
    Ok(photo)
}

fn preview_edge(window: &Window) -> u32 {
    let size = window.viewport_size();
    let pixels = f32::from(size.width.max(size.height)) * window.scale_factor();
    ((pixels * 1.2).ceil() as u32).clamp(1024, 4096)
}

impl Viewer {
    pub(super) fn start_load(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.jobs.load = None;
        self.jobs.warm = None;
        self.jobs.refine = None;
        let request = Request {
            edge: preview_edge(window),
            ..Default::default()
        };
        let cancel = request.cancel.clone();
        let work = cx.background_spawn(async move { fetch(path, &request).await });
        let task = cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.load = None;
                this.clear_display(window, cx);
                if this.reference.is_none() {
                    this.view.reset(Preferences::get(cx).start_size.into());
                }
                match result {
                    Ok(photo) => {
                        this.display = Some(Displayed::new(photo));
                        if let Some(path) = &this.path {
                            Preferences::edit(cx, |settings| settings.remember(path));
                        }
                        this.play(window, cx);
                        this.read_metadata(cx);
                        this.refine(window, cx);
                        this.prefetch(window, cx);
                    }
                    Err(error) => this.error = Some(error.to_string()),
                }
                this.schedule_slide(window, cx);
                this.refresh_thumbnails(window, cx);
                cx.notify();
            });
        });
        self.jobs.load = Some(Job {
            _completion: task,
            cancel,
        });
    }

    pub(super) fn prefetch(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !Preferences::get(cx).prefetch
            || self.jobs.load.is_some()
            || self.catalog.len() < 2
            || self.display.is_none()
        {
            return;
        }
        let mut paths = Vec::new();
        let steps = if self.backward {
            [Step::Previous, Step::Next]
        } else {
            [Step::Next, Step::Previous]
        };
        for step in steps {
            if let Some(index) = self.catalog.target(step, Preferences::get(cx).wrap)
                && let Some(path) = self.catalog.at(index)
                && !paths.iter().any(|p| p == path)
            {
                paths.push(path.to_owned());
            }
        }
        let request = Request {
            edge: preview_edge(window),
            speculative: true,
            ..Default::default()
        };
        let cancel = request.cancel.clone();
        let delay = cx.background_executor().timer(Duration::from_millis(65));
        let task = cx.background_spawn(async move {
            delay.await;
            for path in paths {
                if request.cancel.is_cancelled() {
                    break;
                }
                let _ = fetch(path, &request).await;
            }
        });
        self.jobs.warm = Some(Job {
            _completion: task,
            cancel,
        });
    }

    /// Preserve the current placement while a sharper texture is produced.
    /// Debounce wheel bursts and never restart an animation on zoom.
    pub(super) fn refine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.refine = None;
        if self.jobs.load.is_some() || self.jobs.transform.is_some() {
            return;
        }
        let (Some(display), Some(space), Some(path)) =
            (&self.display, self.space(window), self.path.clone())
        else {
            return;
        };
        if display.pixels.frame_count() != 1 {
            return;
        }
        let placement = self.view.place(space);
        let target = (placement.extent[0].max(placement.extent[1]) * space.dpi).ceil() as u32;
        let mut request = Request {
            edge: target,
            ..Default::default()
        };
        if display.photo.format == decode::Format::Raster(image::ImageFormat::Jpeg)
            && space.image[0].max(space.image[1]) > 3072
            && placement.scale >= 0.5
            && let Some(visible) = Region::visible(placement, space, 0)
            && let Some(region) = Region::visible(placement, space, 160).filter(|r| r.suitable())
        {
            let base = display.photo.base.size(0);
            if u32::from(base.width).max(base.height.into()) >= space.image[0].max(space.image[1])
                || display
                    .detail
                    .as_ref()
                    .is_some_and(|d| d.region.contains(visible))
            {
                return;
            }
            self.load_detail(path, region, display.applied, window, cx);
            return;
        }
        if let Some(detail) = self.display.as_mut().and_then(|d| d.detail.take()) {
            cx.drop_image(detail.pixels, Some(window));
        }
        let Some(display) = &self.display else {
            return;
        };
        if display.photo.covers(&request) {
            return;
        }
        request.edge = target.saturating_mul(3) / 2;
        let op = display.applied;
        let cancel = request.cancel.clone();
        self.jobs.warm = None;
        let delay = cx.background_executor().timer(Duration::from_millis(125));
        let work = cx.background_spawn(async move {
            delay.await;
            let photo = fetch(path, &request).await.ok()?;
            let pixels = photo.transformed(op, &request.cancel).await?;
            Some((photo, pixels))
        });
        let task = cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.refine = None;
                if let (Some((photo, pixels)), Some(display)) = (result, this.display.as_mut())
                    && photo.dimensions == display.photo.dimensions
                    && op == display.applied
                {
                    let old = std::mem::replace(&mut display.pixels, pixels);
                    display.photo = photo;
                    cx.drop_image(old, Some(window));
                    cx.notify();
                }
            });
        });
        self.jobs.refine = Some(Job {
            _completion: task,
            cancel,
        });
    }

    fn load_detail(
        &mut self,
        path: PathBuf,
        region: Region,
        op: Transform,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.jobs.warm = None;
        let cancel = Cancel::default();
        let check = cancel.clone();
        let delay = cx.background_executor().timer(Duration::from_millis(95));
        let work = cx.background_spawn(async move {
            delay.await;
            let _permit = WORK.lock().await;
            let frame = decode::read_region(&path, region, op, &check).ok()?;
            Some(super::Detail {
                region,
                pixels: Arc::new(RenderImage::new(vec![frame])),
            })
        });
        let task = cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.refine = None;
                if let (Some(detail), Some(display)) = (result, this.display.as_mut())
                    && display.applied == op
                {
                    if let Some(old) = display.detail.replace(detail) {
                        cx.drop_image(old.pixels, Some(window));
                    }
                    cx.notify();
                }
            });
        });
        self.jobs.refine = Some(Job {
            _completion: task,
            cancel,
        });
    }

    pub(super) fn transform(&mut self, op: Transform, window: &mut Window, cx: &mut Context<Self>) {
        if self.jobs.load.is_some() {
            return;
        }
        let Some(display) = &self.display else { return };
        self.jobs.refine = None;
        self.jobs.warm = None;
        self.jobs.transform = None;
        self.transform = op;
        let photo = display.photo.clone();
        let cancel = Cancel::default();
        let check = cancel.clone();
        let work = cx.background_spawn(async move { photo.transformed(op, &check).await });
        let task = cx.spawn_in(window, async move |view, cx| {
            let pixels = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.transform = None;
                if let (Some(pixels), Some(display)) = (pixels, this.display.as_mut()) {
                    let old = std::mem::replace(&mut display.pixels, pixels);
                    if !Arc::ptr_eq(&display.pixels, &old) {
                        cx.drop_image(old, Some(window));
                    }
                    if let Some(old) = display.detail.take() {
                        cx.drop_image(old.pixels, Some(window));
                    }
                    display.applied = op;
                    this.view = Default::default();
                    this.refine(window, cx);
                    cx.notify();
                }
            });
        });
        self.jobs.transform = Some(Job {
            _completion: task,
            cancel,
        });
    }
}

pub(super) fn set_budget(mib: u32) {
    cache().resize(mib as usize * MIB);
}

pub(super) async fn clipboard(
    path: PathBuf,
    photo: Photo,
    op: Transform,
    index: usize,
) -> Result<bool> {
    let request = Request::default();
    let original = if photo.covers(&request) {
        photo
    } else {
        fetch(path, &request).await?
    };
    let size = original.base.size(index);
    let (w, h) = (u32::from(size.width), u32::from(size.height));
    let reduced = (w, h) != original.dimensions;
    let _permit = WORK.lock().await;
    let data = original.base.as_bytes(index).context("Missing frame")?;
    let mut rgba = op.apply(data, w, h).context("Bad image buffer")?;
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    crate::platform::write_image(rgba)?;
    Ok(reduced)
}

pub(super) async fn thumbnail(path: PathBuf, cancel: Cancel) -> Result<Arc<RenderImage>> {
    use image::{ImageBuffer, Rgba, imageops};
    let request = Request {
        edge: 160,
        first_frame: true,
        speculative: true,
        cancel,
    };
    let stamp = Stamp::read(&path)?;
    let _permit = WORK.lock().await;
    request.cancel.check()?;
    let base = if let Some(cached) = hit(&path, stamp, &request) {
        cached.base
    } else {
        // A first-frame-only GIF must never enter the full-image cache.
        Photo::from(decode::load_for(&path, &request)?).base
    };
    let size = base.size(0);
    let (w, h) = (u32::from(size.width), u32::from(size.height));
    if base.frame_count() == 1 && w.max(h) <= 160 {
        return Ok(base);
    }
    let data = base.as_bytes(0).context("No image data")?;
    let frame = ImageBuffer::<Rgba<u8>, _>::from_raw(w, h, data).context("Bad frame")?;
    let ratio = (160.0 / w.max(h) as f32).min(1.);
    let small = imageops::thumbnail(
        &frame,
        ((w as f32 * ratio).round() as u32).max(1),
        ((h as f32 * ratio).round() as u32).max(1),
    );
    Ok(Arc::new(RenderImage::new(vec![Frame::new(small)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_hit_reuses_identical_pixels_and_replacement_is_seen() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("cache.bmp");
        image::RgbImage::new(101, 80).save(&path)?;
        futures_lite::future::block_on(async {
            let preview = Request {
                edge: 64,
                speculative: true,
                ..Default::default()
            };
            let first = fetch(path.clone(), &preview).await?;
            assert_eq!(first.decoded_bytes(), 64 * 51 * 4);
            let next = fetch(path.clone(), &preview).await?;
            assert!(Arc::ptr_eq(&first.base, &next.base));
            let detail = fetch(path.clone(), &Request::default()).await?;
            assert!(!Arc::ptr_eq(&detail.base, &first.base));
            let from_large = fetch(path.clone(), &preview).await?;
            assert!(Arc::ptr_eq(&detail.base, &from_large.base));
            image::RgbImage::new(57, 41).save(&path)?;
            let replaced = fetch(path.clone(), &preview).await?;
            assert_eq!(replaced.dimensions, (57, 41));
            assert!(!Arc::ptr_eq(&replaced.base, &first.base));
            invalidate(&path);
            Ok(())
        })
    }
}
