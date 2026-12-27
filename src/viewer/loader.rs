//! Shared decoded-byte cache. A cooperative gate serializes memory-heavy
//! decodes and transformations. Cache hits never wait for a running decode.
use super::{Displayed, Photo, Viewer};
use crate::preferences::Preferences;
use anyhow::{Context as _, Result, ensure};
use gpui::{BackgroundExecutor, Context, RenderImage, Task, Window, prelude::*};
use image::Frame;
use lumaview::region::Region;
use lumaview::{
    cache::Cache,
    catalog::Step,
    decode::{self, Cancel, Request, Scaling},
    transform::Transform,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, SystemTime},
};

const MIB: usize = 1024 * 1024;
const DEFAULT_BUDGET: usize = lumaview::config::DEFAULT_CACHE_MIB as usize * MIB;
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

/// The next request may target a file already being decoded. Hand its
/// cancellation guard to the foreground instead of throwing away that work.
pub(super) struct Preload {
    job: Job,
    active: Arc<Mutex<Option<PathBuf>>>,
}

impl Preload {
    fn promote(self, path: &Path) -> Option<Job> {
        let active = self.active.lock().ok()?.take()?;
        (active == path).then_some(self.job)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    size: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    #[cfg(windows)]
    identity: Option<(u64, u64, Option<u64>)>,
}

impl Stamp {
    pub(super) fn read(path: &Path) -> Result<Self> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        #[cfg(not(windows))]
        let meta = fs::metadata(path).context("Cannot access this file")?;
        #[cfg(windows)]
        let file = fs::File::open(path).context("Cannot access this file")?;
        #[cfg(windows)]
        let meta = file.metadata()?;
        ensure!(meta.is_file(), "Choose a regular image file");
        Ok(Self {
            size: meta.len(),
            modified: meta.modified().ok(),
            #[cfg(unix)]
            identity: (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec()),
            #[cfg(windows)]
            identity: winapi_util::file::information(&file).ok().map(|id| {
                (
                    id.volume_serial_number(),
                    id.file_index(),
                    id.creation_time(),
                )
            }),
        })
    }
}

#[derive(Clone, Copy)]
enum Pane {
    Current,
    Reference,
}
impl Pane {
    fn display(self, viewer: &mut Viewer) -> Option<&mut Displayed> {
        match self {
            Self::Current => viewer.display.as_mut(),
            Self::Reference => viewer.reference.as_mut().map(|r| &mut r.display),
        }
    }
    fn job(self, viewer: &mut Viewer) -> &mut Option<Job> {
        match self {
            Self::Current => &mut viewer.jobs.refine,
            Self::Reference => &mut viewer.jobs.reference,
        }
    }
}

enum Upgrade {
    Area(super::Detail),
    Full(Photo, Arc<RenderImage>),
}

type Photos = Cache<PathBuf, Photo>;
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

pub(super) fn invalidate_directory(dir: &Path) {
    cache().retain_keys(|path| path.parent() != Some(dir));
}

impl Photo {
    fn decoded_bytes(&self) -> usize {
        self.allocated
    }

    fn covers(&self, request: &Request) -> bool {
        let size = self.base.size(0);
        let (w, h) = self.dimensions;
        let edge = match self.scaling {
            Scaling::Vector { max_edge } => request.edge.min(max_edge),
            Scaling::Raster | Scaling::Regions => request.output_edge(w, h),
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
        .filter(|entry| entry.stamp == Some(stamp) && entry.covers(request))
        .cloned()
}

async fn fetch(path: PathBuf, request: &Request) -> Result<Photo> {
    request.cancel.check()?;
    let stamp = Stamp::read(&path)?;
    if let Some(photo) = hit(&path, stamp, request) {
        return Ok(photo);
    }
    if request.preload_budget.is_some() {
        ensure!(stamp.size <= 128 * MIB as u64, "Large file deferred");
    }
    let _permit = WORK.lock().await;
    request.cancel.check()?;
    // The stamp may have changed while we waited for the gate. A prior
    // requester may also have populated the cache in the meantime.
    let stamp = Stamp::read(&path)?;
    if let Some(photo) = hit(&path, stamp, request) {
        return Ok(photo);
    }
    let photo = decode_stable(&path, stamp, request, decode::load_for)?;
    let bytes = photo.decoded_bytes();
    let mut cache = cache();
    if request
        .preload_budget
        .is_none_or(|budget| bytes <= budget.min(cache.budget() / 2))
    {
        cache.put(path, photo.clone(), bytes);
    }
    Ok(photo)
}

/// An editor can replace the file between the header and the last row.
/// Never publish that result. Allow one retry for a foreground read only.
fn decode_stable(
    path: &Path,
    mut stamp: Stamp,
    request: &Request,
    mut decode: impl FnMut(&Path, &Request) -> Result<decode::Decoded>,
) -> Result<Photo> {
    for attempt in 0..2 {
        request.cancel.check()?;
        let result = decode(path, request);
        request.cancel.check()?;
        let after = Stamp::read(path)?;
        if after == stamp {
            let mut photo = Photo::from(result?);
            photo.stamp = Some(stamp);
            return Ok(photo);
        }
        if request.preload_budget.is_some() || attempt != 0 {
            break;
        }
        stamp = after;
    }
    anyhow::bail!("File changed while opening. Reload to try again.")
}

/// Budget first for the active image. At larger viewports there may only
/// be room for the neighbor in the current direction, or for neither.
fn preload_plan(budget: usize, active: usize, neighbors: usize) -> Option<(usize, usize)> {
    let room = budget.saturating_sub(active);
    let count = (room / active.max(1)).min(neighbors).min(2);
    room.checked_div(count)
        .map(|bytes| (count, bytes.min(budget / 2)))
}

pub(super) fn viewport(window: &Window) -> [u32; 2] {
    let size = window.viewport_size();
    [size.width, size.height].map(|px| (f32::from(px) * window.scale_factor()).ceil() as u32)
}

/// A window can be closed or superseded while its first image is decoding.
/// Dropping this handle stops the worker even if the UI never received it.
pub(super) struct PendingPhoto {
    work: Task<Result<Photo>>,
    cancel: Cancel,
}

impl PendingPhoto {
    pub(super) fn start(path: PathBuf, pixels: [u32; 2], executor: &BackgroundExecutor) -> Self {
        let request = Request::fit(pixels);
        Self {
            cancel: request.cancel.clone(),
            work: executor.spawn(async move { fetch(path, &request).await }),
        }
    }
}

impl Drop for PendingPhoto {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl Viewer {
    pub(super) fn start_load(
        &mut self,
        mut pending: PendingPhoto,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.jobs.load = None;
        let promoted = self
            .jobs
            .warm
            .take()
            .and_then(|next| next.promote(self.path.as_deref()?));
        self.jobs.refine = None;
        // If the decoder won the race with window creation, paint the file
        // in the first frame. Never wait for a worker on the UI thread.
        if pending.work.is_ready()
            && let std::task::Poll::Ready(result) = std::pin::Pin::new(&mut pending.work)
                .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
        {
            self.finish_load(result, window, cx);
            return;
        }
        self.jobs.load = Some(cx.spawn_in(window, async move |view, cx| {
            // fetch rechecks the cache after acquiring WORK. A speculative
            // budget miss still falls through to a normal foreground decode.
            let result = (&mut pending.work).await;
            drop(promoted);
            let _ = view.update_in(cx, |this, window, cx| {
                this.finish_load(result, window, cx);
            });
        }));
    }

    fn finish_load(&mut self, result: Result<Photo>, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.load = None;
        self.jobs.opening_label = None;
        self.clear_display(window, cx);
        if self.reference.is_none() {
            self.view.reset(Preferences::get(cx).start_size.into());
        }
        match result {
            Ok(photo) => {
                self.display = Some(Displayed::new(photo));
                if let Some(path) = &self.path {
                    Preferences::edit(cx, |settings| settings.remember(path));
                }
                self.play(window, cx);
                self.read_metadata(cx);
                self.refine(window, cx);
                self.prefetch(window, cx);
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        self.schedule_slide(window, cx);
        self.refresh_thumbnails(window, cx);
        cx.notify();
    }

    pub(super) fn prefetch(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.jobs.warm = None;
        let Some(display) = &self.display else { return };
        if !window.is_visible()
            || !Preferences::get(cx).prefetch
            || self.jobs.load.is_some()
            || self.catalog.len() < 2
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
        let budget = Preferences::get(cx).cache_mib as usize * MIB;
        let Some((count, per_image)) =
            preload_plan(budget, display.photo.decoded_bytes(), paths.len())
        else {
            return;
        };
        paths.truncate(count);
        let request = Request {
            preload_budget: Some(per_image),
            ..Request::fit(viewport(window))
        };
        let cancel = request.cancel.clone();
        let large =
            display.photo.scaling == Scaling::Regions && display.photo.bytes >= 4 * MIB as u64;
        let delay = cx
            .background_executor()
            .timer(Duration::from_millis(if large { 18 } else { 65 }));
        let active = Arc::new(Mutex::new(None));
        let current = active.clone();
        let task = cx.background_spawn(async move {
            delay.await;
            for path in paths {
                if request.cancel.is_cancelled() {
                    break;
                }
                if let Ok(mut slot) = current.lock() {
                    *slot = Some(path.clone());
                }
                let _ = fetch(path, &request).await;
                if current
                    .lock()
                    .ok()
                    .and_then(|mut slot| slot.take())
                    .is_none()
                {
                    break; // Promoted. Do not start the other neighbor.
                }
            }
        });
        self.jobs.warm = Some(Preload {
            active,
            job: Job {
                _completion: task,
                cancel,
            },
        });
    }

    /// Both sides keep their last texture while higher quality pixels are
    /// being produced. Never replace a pinned reference with a newer file.
    pub(super) fn refine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.refine = None;
        self.jobs.reference = None;
        if !window.is_visible() || self.jobs.load.is_some() || self.jobs.transform.is_some() {
            return;
        }
        let Some(space) = self.space(window) else {
            return;
        };
        self.refine_pane(Pane::Current, space, window, cx);
        if let Some(other) = self.reference_space(space) {
            self.refine_pane(Pane::Reference, other, window, cx);
        }
    }

    fn refine_pane(
        &mut self,
        pane: Pane,
        space: lumaview::geometry::Space,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = match pane {
            Pane::Current => self.path.clone(),
            Pane::Reference => self.reference.as_ref().map(|r| r.path.clone()),
        };
        let placement = self.view.place(space);
        let (Some(path), Some(display)) = (path, pane.display(self)) else {
            return;
        };
        if display.pixels.frame_count() != 1 {
            return;
        }
        let Some(stamp) = display.photo.stamp else {
            return;
        };
        let op = display.applied;
        let target = placement.physical_edge(space.dpi);
        let mut request = Request {
            edge: target,
            ..Default::default()
        };
        let base = display.photo.base.size(0);
        let decoded_edge = u32::from(base.width).max(base.height.into());
        let region = if display.photo.scaling == Scaling::Regions
            && let Some((visible, region)) = Region::detail(placement, space, decoded_edge)
        {
            if display
                .detail
                .as_ref()
                .is_some_and(|d| d.region.contains(visible))
            {
                return;
            }
            Some(region)
        } else {
            if let Some(detail) = display.detail.take() {
                cx.drop_image(detail.pixels, Some(window));
            }
            if display.photo.covers(&request) {
                return;
            }
            request.edge = target.saturating_mul(3) / 2;
            None
        };
        self.jobs.warm = None;
        let cancel = request.cancel.clone();
        let delay = cx
            .background_executor()
            .timer(Duration::from_millis(if region.is_some() {
                95
            } else {
                125
            }));
        let work = cx.background_spawn(async move {
            delay.await;
            if Stamp::read(&path).ok() != Some(stamp) {
                return None;
            }
            if let Some(region) = region {
                let _permit = WORK.lock().await;
                let frame = decode::read_region(&path, region, op, &request.cancel).ok()?;
                if Stamp::read(&path).ok() != Some(stamp) {
                    return None;
                }
                Some(Upgrade::Area(super::Detail {
                    region,
                    pixels: Arc::new(RenderImage::new(vec![frame])),
                }))
            } else {
                let photo = fetch(path, &request).await.ok()?;
                if photo.stamp != Some(stamp) {
                    return None;
                }
                let pixels = photo.transformed(op, &request.cancel).await?;
                Some(Upgrade::Full(photo, pixels))
            }
        });
        let task = cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                *pane.job(this) = None;
                let (Some(result), Some(display)) = (result, pane.display(this)) else {
                    return;
                };
                if display.applied != op || display.photo.stamp != Some(stamp) {
                    return;
                }
                match result {
                    Upgrade::Area(detail) => {
                        if let Some(old) = display.detail.replace(detail) {
                            cx.drop_image(old.pixels, Some(window));
                        }
                    }
                    Upgrade::Full(photo, pixels)
                        if photo.dimensions == display.photo.dimensions =>
                    {
                        let old = std::mem::replace(&mut display.pixels, pixels);
                        display.photo = photo;
                        if !Arc::ptr_eq(&display.pixels, &old) {
                            cx.drop_image(old, Some(window));
                        }
                    }
                    _ => return,
                }
                cx.notify();
            });
        });
        *pane.job(self) = Some(Job {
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

/// Re-read at a higher resolution only if the file still describes the
/// visible frame. Never put an unobserved replacement file on the clipboard.
async fn clipboard_source(path: PathBuf, photo: Photo) -> Photo {
    let request = Request::default();
    if !photo.covers(&request)
        && photo.stamp.is_some()
        && let Ok(candidate) = fetch(path, &request).await
        && candidate.stamp == photo.stamp
    {
        return candidate;
    }
    photo
}

pub(super) async fn clipboard(
    path: PathBuf,
    photo: Photo,
    op: Transform,
    index: usize,
) -> Result<bool> {
    // Limit in-flight image copies without making navigation wait for an
    // external application or a compositor to take ownership of the data.
    static CLIPBOARD: async_lock::Mutex<()> = async_lock::Mutex::new(());
    let _copy = CLIPBOARD.lock().await;
    let original = clipboard_source(path, photo).await;
    let size = original.base.size(index);
    let (w, h) = (u32::from(size.width), u32::from(size.height));
    let reduced = w < original.dimensions.0 || h < original.dimensions.1;
    let mut rgba = {
        let _permit = WORK.lock().await;
        let data = original.base.as_bytes(index).context("Missing frame")?;
        op.apply(data, w, h).context("Bad image buffer")?
    };
    drop(original);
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
        viewport: None,
        first_frame: true,
        preload_budget: None,
        cancel,
    };
    let stamp = Stamp::read(&path)?;
    let _permit = WORK.lock().await;
    request.cancel.check()?;
    let base = if let Some(cached) = hit(&path, stamp, &request) {
        cached.base
    } else {
        // Never cache just the first frame as a complete animation.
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
    fn atomic_replacement_with_same_size_and_time_is_not_a_cache_hit() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("image.bmp");
        let second = dir.path().join("new.bmp");
        image::RgbImage::from_pixel(30, 20, image::Rgb([240, 0, 0])).save(&path)?;
        image::RgbImage::from_pixel(30, 20, image::Rgb([0, 240, 0])).save(&second)?;
        let modified = fs::metadata(&path)?.modified()?;
        fs::OpenOptions::new()
            .write(true)
            .open(&second)?
            .set_modified(modified)?;
        let old = futures_lite::future::block_on(fetch(path.clone(), &Request::default()))?;
        fs::rename(&second, &path)?;
        let after = Stamp::read(&path)?;
        let before = old.stamp.context("Initial stamp")?;
        assert_eq!(before.size, after.size);
        assert_eq!(before.modified, after.modified);
        assert!(before != after);
        let new = futures_lite::future::block_on(fetch(path.clone(), &Request::default()))?;
        assert_eq!(
            &new.base.as_bytes(0).expect("frame")[..4],
            &[0, 240, 0, 255]
        );
        assert!(!Arc::ptr_eq(&new.base, &old.base));
        invalidate(&path);
        Ok(())
    }

    #[test]
    fn a_change_mid_decode_retries_once_and_never_returns_unstable_data() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("change.bmp");
        for (preloading, keep_changing) in [(false, false), (false, true), (true, false)] {
            let request = Request {
                preload_budget: preloading.then_some(65536),
                ..Default::default()
            };
            image::RgbImage::new(9, 4).save(&path)?;
            let mut count = 0;
            let result = decode_stable(&path, Stamp::read(&path)?, &request, |path, request| {
                count += 1;
                let data = decode::load_for(path, request)?;
                if count == 1 || keep_changing {
                    image::RgbImage::new(12 * count, 4).save(path)?;
                }
                Ok(data)
            });
            assert_eq!(count, if preloading { 1 } else { 2 });
            if keep_changing || preloading {
                assert!(result.is_err());
            } else {
                assert_eq!(result?.dimensions, (12, 4));
            }
        }
        Ok(())
    }

    #[test]
    fn only_the_selected_preload_survives_navigation() {
        for selected in ["next.jpg", "other.jpg"] {
            let cancel = Cancel::default();
            let active = Arc::new(Mutex::new(Some(PathBuf::from("next.jpg"))));
            let preload = Preload {
                job: Job {
                    _completion: Task::ready(()),
                    cancel: cancel.clone(),
                },
                active: active.clone(),
            };
            let promoted = preload.promote(Path::new(selected));
            assert_eq!(promoted.is_some(), selected == "next.jpg");
            assert!(active.lock().expect("slot").is_none());
            assert_eq!(cancel.is_cancelled(), promoted.is_none());
            drop(promoted);
            assert!(cancel.is_cancelled());
        }
    }

    #[test]
    fn preload_reserves_current_pixels_before_adjacent_files() {
        assert_eq!(preload_plan(64, 12, 2), Some((2, 26)));
        assert_eq!(preload_plan(64, 26, 2), Some((1, 32)));
        assert_eq!(preload_plan(64, 40, 2), None);
        assert_eq!(preload_plan(64, 12, 0), None);
        assert_eq!(preload_plan(64, 12, 1), Some((1, 32)));
    }

    #[test]
    fn vector_cache_respects_each_documents_render_limit() -> Result<()> {
        let dir = tempfile::tempdir()?;
        for (name, defs, limit) in [
            ("plain.svg", "", 4096),
            ("effects.svg", "<defs><filter id='f'/></defs>", 2048),
        ] {
            let path = dir.path().join(name);
            fs::write(
                &path,
                format!(
                    "<svg xmlns='http://www.w3.org/2000/svg' width='128' height='1'>{defs}<rect width='128' height='1'/></svg>"
                ),
            )?;
            futures_lite::future::block_on(async {
                let small = Request {
                    edge: 256,
                    ..Default::default()
                };
                let preview = fetch(path.clone(), &small).await?;
                assert!(!preview.covers(&Request::default()));
                let full = fetch(path.clone(), &Request::default()).await?;
                assert_eq!(u32::from(full.base.size(0).width), limit);
                let again = fetch(path.clone(), &Request::default()).await?;
                assert!(Arc::ptr_eq(&full.base, &again.base));
                invalidate(&path);
                Ok::<(), anyhow::Error>(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn replacing_a_file_cannot_swap_clipboard_pixels() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("copy.png");
        image::RgbImage::new(340, 240).save(&path)?;
        futures_lite::future::block_on(async {
            let preview = Request {
                edge: 96,
                ..Default::default()
            };
            let shown = fetch(path.clone(), &preview).await?;
            let upgraded = clipboard_source(path.clone(), shown.clone()).await;
            assert_eq!(u32::from(upgraded.base.size(0).width), 340);
            image::RgbImage::new(60, 30).save(&path)?;
            let fallback = clipboard_source(path.clone(), shown.clone()).await;
            assert!(Arc::ptr_eq(&shown.base, &fallback.base));
            invalidate(&path);
            Ok(())
        })
    }

    #[test]
    fn cache_hit_reuses_identical_pixels_and_replacement_is_seen() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("cache.bmp");
        image::RgbImage::new(101, 80).save(&path)?;
        futures_lite::future::block_on(async {
            let preview = Request {
                edge: 64,
                preload_budget: Some(1 << 20),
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
