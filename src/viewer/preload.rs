//! At rest, preload both neighbors. During a JPEG run, use the second
//! slot in the travel direction. In a run of small images, give a larger
//! JPEG a head start without increasing the number of active decoders.
use super::{
    Photo, Viewer,
    loader::{Job, Stamp, fetch_on, viewport},
};
use crate::preferences::Preferences;
use gpui::{AppContext, Context, Window};
use lumaview::{
    catalog::Step,
    config::StartSize,
    decode::{self, MAX_PARALLEL_PREVIEW_BYTES, Request, Scaling},
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, OnceLock},
    time::Duration,
};

const MIB: usize = 1024 * 1024;
const SMALL_JPEG_EDGE: u32 = 1024;
const SMALL_FILE_BYTES: u64 = 256 * 1024;
// The immediate neighbor remains the first job. This bounds the second
// worker to four metadata reads, even after a jump or direction change.
const LOOKAHEAD: usize = 5;

static MULTICORE: LazyLock<bool> =
    LazyLock::new(|| std::thread::available_parallelism().is_ok_and(|n| n.get() >= 2));

/// A pause need not invalidate the two previews requested ahead.
/// Only carry a rapid sequence over one slow step. Regular single-step
/// browsing must return to full-size fit and bidirectional prefetch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Paging {
    Idle,
    Rapid,
    Resumed,
}

impl Paging {
    pub(super) fn next(self, same_direction: bool, quick: bool, warm: bool) -> Self {
        match (same_direction, quick) {
            (true, true) => Self::Rapid,
            (true, false) if self == Self::Rapid && warm => Self::Resumed,
            _ => Self::Idle,
        }
    }

    pub(super) fn active(self) -> bool {
        self != Self::Idle
    }

    // When keys repeat faster than the ordinary 65 ms delay, the timer
    // can be cancelled on every step. Even a single available slot is useful.
    // Keep the opposite neighbor delayed and use the existing worker.
    fn eager_neighbor(self, index: usize, format: decode::Format, next: &Path) -> bool {
        index == 0
            && self.active()
            && format == decode::Format::Raster(image::ImageFormat::Jpeg)
            && lumaview::catalog::jpeg_path(next)
    }
}

/// The second worker either starts one job or reports how far it checked.
/// A miss is only a hint for future speculation. The next image is always
/// eligible for the first slot, including after replacement or an I/O error.
#[derive(Debug)]
enum Probe {
    Started(PathBuf),
    SkippedThrough(PathBuf),
}

/// Hand the cancellation guard of a matching preload to the foreground.
struct Neighbor {
    path: PathBuf,
    job: Job,
    probe: Arc<OnceLock<Probe>>,
    preview_only: bool,
    reduced_fit: bool,
}

impl Neighbor {
    fn started_for(&self, path: &Path) -> bool {
        !self.job.cancel.is_cancelled()
            && matches!(self.probe.get(), Some(Probe::Started(actual)) if actual == path)
    }

    fn target(&self) -> &Path {
        match self.probe.get() {
            Some(Probe::Started(actual)) => actual,
            _ => &self.path,
        }
    }
}

#[derive(Default)]
pub(super) struct Preload {
    items: Vec<Neighbor>,
    directional: bool,
}

impl Preload {
    // A matching request can be in flight, completed, or already evicted.
    // The foreground still checks the file stamp and falls back to decoding.
    pub(super) fn can_resume(&self, path: &Path) -> bool {
        // A single reduced fit can bridge one pause too. Only directional
        // batches may carry another job across a step in promote().
        self.items
            .iter()
            .any(|item| (self.directional || item.reduced_fit) && item.started_for(path))
    }

    fn take(&mut self, path: &Path) -> Option<Neighbor> {
        let index = self.items.iter().position(|n| n.target() == path)?;
        Some(self.items.swap_remove(index))
    }

    // A skipped second job must not occupy the eager first slot when
    // the user advances. Let the regular worker start it immediately.
    fn carry(&mut self, path: &Path) -> Option<Neighbor> {
        if !self.directional {
            return None;
        }
        self.take(path).filter(|item| item.started_for(path))
    }

    // In a small-image run, the overlapping part of the window has
    // already been probed. Keep the immediate neighbor unconditionally.
    fn skip_checked(&self, paths: &mut Vec<&Path>) {
        if !self.directional || paths.len() < 2 {
            return;
        }
        if let Some(through) = self.items.iter().find_map(|n| match n.probe.get() {
            Some(Probe::SkippedThrough(path)) => Some(path),
            Some(Probe::Started(path)) if n.job.cancel.is_cancelled() => Some(path),
            _ => None,
        }) && let Some(end) = paths.iter().position(|p| *p == through)
            && end > 0
        {
            paths.drain(1..=end);
        }
    }

    pub(super) fn promote(&mut self, path: &Path, continuous: bool) -> Option<Job> {
        let selected = self.take(path);
        if !self.directional || !continuous || selected.is_none() {
            self.items.clear();
        }
        // Do not make the foreground wait out a speculative delay.
        selected.filter(|n| n.started_for(path)).map(|n| n.job)
    }
}

/// Budget first for the active image. At larger viewports there may only
/// be room for the neighbor in the current direction, or for neither.
fn preload_plan(budget: usize, active: usize, neighbors: usize) -> Option<(usize, usize)> {
    let room = budget.saturating_sub(active);
    let count = (room / active.max(1)).min(neighbors).min(2);
    room.checked_div(count)
        .map(|bytes| (count, bytes.min(budget / 2)))
}

fn jpeg_distance(rapid: bool, slots: usize, budget: usize, active: usize, edge: u32) -> usize {
    if !rapid || slots != 2 || budget < 64 * MIB || active > MAX_PARALLEL_PREVIEW_BYTES {
        0
    } else if edge <= SMALL_JPEG_EDGE {
        LOOKAHEAD
    } else {
        2
    }
}

fn neighbor_paths(
    catalog: &lumaview::catalog::Catalog,
    backward: bool,
    wrap: bool,
    ahead: usize,
) -> Vec<&Path> {
    let (direction, other) = if backward {
        (Step::Previous, Step::Next)
    } else {
        (Step::Next, Step::Previous)
    };
    let first = catalog.target(direction, wrap);
    if ahead == 0 {
        let second = catalog.target(other, wrap).filter(|i| Some(*i) != first);
        return [first, second]
            .into_iter()
            .flatten()
            .filter_map(|i| catalog.at(i))
            .collect();
    }
    let limit = ahead.min(LOOKAHEAD).min(catalog.len().saturating_sub(1));
    let mut paths = Vec::with_capacity(limit);
    let mut next = first;
    for _ in 0..limit {
        let Some(index) = next else { break };
        let Some(path) = catalog.at(index) else { break };
        if !lumaview::catalog::jpeg_path(path) {
            break;
        }
        paths.push(path);
        let last = catalog.len() - 1;
        next = match (backward, index) {
            (true, 0) => wrap.then_some(last),
            (true, _) => Some(index - 1),
            (false, i) if i == last => wrap.then_some(0),
            (false, _) => Some(index + 1),
        };
    }
    paths
}

impl Photo {
    pub(super) fn large_jpeg(&self) -> bool {
        self.format == decode::Format::Raster(image::ImageFormat::Jpeg)
            && self.dimensions.0.max(self.dimensions.1) > decode::LARGE_JPEG_EDGE
    }
}

fn navigation_request(pixels: [u32; 2], path: &Path, rapid: bool) -> Request {
    Request {
        rapid_jpeg: rapid && lumaview::catalog::jpeg_path(path),
        ..Request::fit(pixels)
    }
}

// Compressed length is only a scheduling hint. Never change the decode
// scale or reject an explicit foreground selection on this basis.
fn check_second(path: &Path) -> Option<Stamp> {
    Stamp::read(path).ok().filter(|stamp| {
        stamp.size > SMALL_FILE_BYTES && stamp.size <= decode::MAX_JPEG_PRELOAD_BYTES
    })
}

fn choose_preview(
    candidates: impl Iterator<Item = PathBuf>,
    probe: &OnceLock<Probe>,
    request: &Request,
) -> Option<(PathBuf, Stamp)> {
    let mut last = None;
    for path in candidates {
        if request.cancel.is_cancelled() {
            return None;
        }
        if let Some(stamp) = check_second(&path) {
            return Some((path, stamp));
        }
        last = Some(path);
    }
    if let Some(path) = last {
        let _ = probe.set(Probe::SkippedThrough(path));
    }
    None
}

fn preload_paths(
    catalog: &lumaview::catalog::Catalog,
    backward: bool,
    wrap: bool,
    ahead: usize,
) -> (Vec<&Path>, bool) {
    if ahead >= 2 && !catalog.is_missing() {
        let paths = neighbor_paths(catalog, backward, wrap, ahead);
        if paths.len() >= 2 {
            return (paths, true);
        }
    }
    (neighbor_paths(catalog, backward, wrap, 0), false)
}

impl Viewer {
    fn paging_fit(&self, cx: &Context<Self>) -> bool {
        self.paging.active()
            && self.reference.is_none()
            && Preferences::get(cx).start_size != StartSize::Original
    }

    pub(super) fn request_for_step(
        &self,
        path: &Path,
        window: &Window,
        cx: &Context<Self>,
    ) -> Request {
        navigation_request(viewport(window), path, self.paging_fit(cx))
    }

    pub(super) fn prefetch(&mut self, window: &Window, cx: &mut Context<Self>) {
        let mut previous = self.jobs.warm.take().unwrap_or_default();
        let Some(display) = &self.display else { return };
        let prefs = Preferences::get(cx);
        if !window.is_visible()
            || !prefs.prefetch
            || self.jobs.load.is_some()
            || self.catalog.len() < 2
        {
            return;
        }
        let budget = prefs.cache_mib as usize * MIB;
        let active = display.photo.decoded_bytes();
        let Some((count, per_image)) = preload_plan(budget, active, self.catalog.len() - 1) else {
            return;
        };
        let large =
            display.photo.scaling == Scaling::Regions && display.photo.bytes >= 4 * MIB as u64;
        let rapid_jpeg = self.paging_fit(cx)
            && *MULTICORE
            && display.photo.format == decode::Format::Raster(image::ImageFormat::Jpeg);
        let (w, h) = display.photo.dimensions;
        let distance = jpeg_distance(rapid_jpeg, count, budget, active, w.max(h));
        let (mut paths, ahead) = preload_paths(&self.catalog, self.backward, prefs.wrap, distance);
        if ahead && distance > 2 {
            previous.skip_checked(&mut paths);
        }
        let mut warm = Preload {
            directional: ahead,
            ..Default::default()
        };
        for (i, &path) in paths.iter().take(count).enumerate() {
            // The last neighbor can move from second to first even when the
            // next slot disappears at a non-wrapping end of the folder.
            if distance > 0
                && i == 0
                && let Some(item) = previous.carry(path)
            {
                warm.items.push(item);
                continue;
            }
            // The nearer image may already occupy the extra slot. Use
            // the ordinary worker for the next one in that case.
            let preview_only =
                ahead && i == 1 && warm.items.first().is_some_and(|n| !n.preview_only);
            if preview_only
                && let Some(item) = paths[1..]
                    .iter()
                    .find_map(|p| previous.carry(p))
                    .filter(|n| n.preview_only)
            {
                warm.items.push(item);
                continue;
            }
            let more = if preview_only {
                paths.iter().skip(2).map(|p| p.to_path_buf()).collect()
            } else {
                Vec::new()
            };
            let allowance = if preview_only {
                per_image.min(MAX_PARALLEL_PREVIEW_BYTES)
            } else {
                per_image
            };
            let request = Request {
                preload_budget: Some(allowance),
                ..self.request_for_step(path, window, cx)
            };
            let cancel = request.cancel.clone();
            let probe = Arc::new(OnceLock::new());
            let active = probe.clone();
            let source = path.to_owned();
            let rapid_neighbor =
                !large && *MULTICORE && self.paging.eager_neighbor(i, display.photo.format, path);
            let reduced_fit = (i == 0 || ahead) && request.may_reduce_jpeg();
            let delay = if ahead || rapid_neighbor {
                0
            } else if large {
                18
            } else {
                65
            };
            let timer = cx
                .background_executor()
                .timer(Duration::from_millis(delay + if i == 1 { 5 } else { 0 }));
            let check_size = ahead && i == 1 && distance > 2;
            let task = cx.background_spawn(async move {
                timer.await;
                let (source, stamp) = if check_size {
                    let Some((source, stamp)) =
                        choose_preview(std::iter::once(source).chain(more), &active, &request)
                    else {
                        return;
                    };
                    (source, Some(stamp))
                } else {
                    (source, None)
                };
                let _ = active.set(Probe::Started(source.clone()));
                if fetch_on(source, &request, preview_only, stamp)
                    .await
                    .is_err()
                {
                    request.cancel.cancel();
                }
            });
            warm.items.push(Neighbor {
                path: path.to_owned(),
                probe,
                preview_only,
                reduced_fit,
                job: Job { task, cancel },
            });
        }
        self.jobs.warm = Some(warm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Task;
    use lumaview::decode::Cancel;

    #[test]
    fn one_pause_can_bridge_two_rapid_runs_but_cannot_keep_single_steps_in_preview() {
        let rapid = Paging::Idle.next(true, true, false);
        assert_eq!(rapid, Paging::Rapid);
        let resume = rapid.next(true, false, true);
        assert_eq!(resume, Paging::Resumed);
        assert!(resume.active());
        assert_eq!(resume.next(true, true, true), Paging::Rapid);
        assert_eq!(resume.next(true, false, true), Paging::Idle);
        assert_eq!(Paging::Idle.next(true, false, true), Paging::Idle);
    }

    #[test]
    fn changing_direction_or_missing_the_preload_ends_a_burst_after_a_pause() {
        assert_eq!(Paging::Rapid.next(true, false, false), Paging::Idle);
        for state in [Paging::Rapid, Paging::Resumed] {
            assert_eq!(state.next(false, true, true), Paging::Idle);
            assert_eq!(state.next(false, false, true), Paging::Idle);
        }
    }

    #[test]
    fn repeated_keys_advance_only_the_matching_jpeg_neighbor() {
        let jpeg = decode::Format::Raster(image::ImageFormat::Jpeg);
        let png = decode::Format::Raster(image::ImageFormat::Png);
        let next = Path::new("image2.JPEG");
        let first = Paging::Idle.next(true, false, false);
        assert!(!first.eager_neighbor(0, jpeg, next));
        let rapid = first.next(true, true, false);
        assert!(rapid.eager_neighbor(0, jpeg, next));
        assert!(!rapid.eager_neighbor(1, jpeg, next));
        assert!(!rapid.eager_neighbor(0, png, next));
        assert!(!rapid.eager_neighbor(0, jpeg, Path::new("next.png")));
        assert!(!rapid.next(false, true, true).eager_neighbor(0, jpeg, next));
        assert!(!rapid.next(true, false, false).eager_neighbor(0, jpeg, next));
    }

    #[test]
    fn a_compressible_4k_jpeg_has_a_smaller_rapid_preview() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("panorama.jpg");
        image::RgbImage::new(3840, 64).save(&path)?;
        let load = |rapid| {
            let request = navigation_request([1960, 1360], &path, rapid);
            decode::load_for(&path, &request).map(Photo::from)
        };
        let full = load(false)?;
        assert!(full.bytes < 4 * MIB as u64);
        assert!(full.large_jpeg());
        let preview = load(true)?;
        assert!(preview.large_jpeg());
        assert_eq!(preview.dimensions, full.dimensions);
        assert!(preview.decoded_bytes() < full.decoded_bytes());
        assert!(u32::from(preview.base.size(0).width) < 1960);
        assert!(u32::from(full.base.size(0).width) >= 1960);
        Ok(())
    }

    #[test]
    fn rapid_jpeg_navigation_preserves_fit_bounds_and_other_formats() {
        let file = Path::new("picture.JPG");
        let edge = |size, rapid| navigation_request(size, file, rapid).jpeg_edge(8192, 5462);
        assert_eq!(edge([980, 680], true), 980);
        assert_eq!(edge([1960, 1360], false), 1960);
        assert_eq!(edge([1960, 1360], true), 1024);
        assert_eq!(edge([3840, 2160], true), 1920);
        assert_eq!(edge([1280, 400], true), 600);
        let request = navigation_request([1960, 1360], Path::new("wide.png"), true);
        assert_eq!(request.output_edge(8192, 5462), 1960);
        assert!(!request.may_reduce_jpeg());
        assert!(!navigation_request([980, 680], file, true).may_reduce_jpeg());
        assert!(!navigation_request([8000, 4000], file, false).may_reduce_jpeg());
        assert!(navigation_request([1960, 1360], file, true).may_reduce_jpeg());
    }

    #[test]
    fn only_the_selected_preload_survives_navigation() {
        for selected in ["next.jpg", "other.jpg"] {
            let cancel = Cancel::default();
            let mut preload = Preload {
                directional: false,
                items: vec![Neighbor {
                    path: "next.jpg".into(),
                    job: Job {
                        task: Task::ready(()),
                        cancel: cancel.clone(),
                    },
                    preview_only: false,
                    reduced_fit: false,
                    probe: Arc::new(OnceLock::from(Probe::Started(PathBuf::from("next.jpg")))),
                }],
            };
            assert!(!preload.can_resume(Path::new("next.jpg")));
            let promoted = preload.promote(Path::new(selected), false);
            assert_eq!(promoted.is_some(), selected == "next.jpg");
            assert!(preload.items.is_empty());
            assert_eq!(cancel.is_cancelled(), promoted.is_none());
            drop(promoted);
            assert!(cancel.is_cancelled());
        }
    }

    #[test]
    fn the_second_file_hint_is_limited_to_regular_files_over_the_cutoff() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("candidate.jpg");
        assert!(check_second(dir.path()).is_none());
        assert!(check_second(&path).is_none());
        let file = std::fs::File::create(&path)?;
        file.set_len(SMALL_FILE_BYTES)?;
        assert!(check_second(&path).is_none());
        file.set_len(SMALL_FILE_BYTES + 1)?;
        assert!(check_second(&path).is_some_and(|stamp| stamp.size == SMALL_FILE_BYTES + 1));
        file.set_len(decode::MAX_JPEG_PRELOAD_BYTES)?;
        assert!(check_second(&path).is_some());
        file.set_len(decode::MAX_JPEG_PRELOAD_BYTES + 1)?;
        assert!(check_second(&path).is_none());
        Ok(())
    }

    #[test]
    fn the_spare_worker_selects_only_one_eligible_file_and_honors_cancellation()
    -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let paths =
            ["missing.jpg", "small.jpg", "large.jpg", "last.jpg"].map(|p| dir.path().join(p));
        std::fs::File::create(&paths[1])?.set_len(SMALL_FILE_BYTES)?;
        std::fs::File::create(&paths[2])?.set_len(SMALL_FILE_BYTES + 1)?;
        std::fs::File::create(&paths[3])?.set_len(SMALL_FILE_BYTES + 2)?;
        let request = Request::default();
        let probe = OnceLock::new();
        let mut candidates = paths.clone().into_iter();
        let (path, stamp) = choose_preview(&mut candidates, &probe, &request).expect("large file");
        assert_eq!(path, paths[2]);
        assert_eq!(stamp.size, SMALL_FILE_BYTES + 1);
        assert_eq!(candidates.len(), 1);
        assert!(probe.get().is_none());
        request.cancel.cancel();
        assert!(choose_preview(candidates, &probe, &request).is_none());
        assert!(probe.get().is_none());
        let request = Request::default();
        assert!(choose_preview(paths.into_iter().take(2), &probe, &request).is_none());
        assert!(matches!(probe.get(), Some(Probe::SkippedThrough(p)) if p.ends_with("small.jpg")));
        Ok(())
    }

    fn spare(probe: Probe) -> Preload {
        Preload {
            directional: true,
            items: vec![Neighbor {
                path: "2.jpg".into(),
                probe: Arc::new(OnceLock::from(probe)),
                preview_only: true,
                reduced_fit: false,
                job: Job {
                    task: Task::ready(()),
                    cancel: Cancel::default(),
                },
            }],
        }
    }

    #[test]
    fn only_the_actual_preview_can_be_promoted_and_a_failed_job_cannot_resume() {
        let selected = Path::new("5.jpg");
        let mut warm = spare(Probe::Started(selected.into()));
        assert!(!warm.can_resume(Path::new("2.jpg")));
        assert!(warm.carry(Path::new("2.jpg")).is_none());
        assert!(warm.can_resume(selected));
        assert!(warm.promote(selected, true).is_some());
        assert!(warm.items.is_empty());
        let mut failed = spare(Probe::Started(selected.into()));
        failed.items[0].job.cancel.cancel();
        assert!(!failed.can_resume(selected));
        assert!(failed.promote(selected, true).is_none());
    }

    #[test]
    fn overlapping_probes_never_skip_the_immediate_image_or_an_unseen_tail() {
        let [a, b, c, d] = ["2.jpg", "3.jpg", "4.jpg", "5.jpg"].map(Path::new);
        for (end, expected) in [
            (a, vec![a, b, c, d]),
            (c, vec![a, d]),
            (d, vec![a]),
            (Path::new("outside.jpg"), vec![a, b, c, d]),
        ] {
            let warm = spare(Probe::SkippedThrough(end.into()));
            let mut paths = vec![a, b, c, d];
            warm.skip_checked(&mut paths);
            assert_eq!(paths, expected);
            assert!(!warm.can_resume(a));
        }
    }

    #[test]
    fn a_skipped_second_file_cannot_displace_the_eager_first_job() {
        for (directional, started) in [(false, true), (true, false), (true, true)] {
            let cancel = Cancel::default();
            let path = PathBuf::from("next.jpg");
            let mut warm = Preload {
                directional,
                items: vec![Neighbor {
                    path: path.clone(),
                    job: Job {
                        task: Task::ready(()),
                        cancel: cancel.clone(),
                    },
                    preview_only: true,
                    reduced_fit: true,
                    probe: if started {
                        Arc::new(OnceLock::from(Probe::Started(path.clone())))
                    } else {
                        Arc::default()
                    },
                }],
            };
            let carried = warm.carry(&path);
            assert_eq!(carried.is_some(), directional && started);
            assert_eq!(cancel.is_cancelled(), directional && !started);
            assert_eq!(warm.items.is_empty(), directional);
            drop(carried);
            drop(warm);
            assert!(cancel.is_cancelled());
        }
    }

    #[test]
    fn promotion_skips_delayed_jobs_and_cancels_unrelated_work() {
        let cancel = Cancel::default();
        let other = Cancel::default();
        let item = |name: &str, cancel: Cancel, started| Neighbor {
            path: name.into(),
            job: Job {
                task: Task::ready(()),
                cancel,
            },
            preview_only: false,
            reduced_fit: false,
            probe: if started {
                Arc::new(OnceLock::from(Probe::Started(PathBuf::from(name))))
            } else {
                Arc::default()
            },
        };
        let mut batch = Preload {
            items: vec![
                item("2.jpg", cancel.clone(), false),
                item("3.jpg", other.clone(), true),
            ],
            directional: true,
        };
        assert!(!batch.can_resume(Path::new("2.jpg")));
        assert!(batch.can_resume(Path::new("3.jpg")));
        assert!(!batch.can_resume(Path::new("other.jpg")));
        assert!(batch.promote(Path::new("2.jpg"), true).is_none());
        assert!(cancel.is_cancelled());
        assert!(!other.is_cancelled());
        assert!(batch.promote(Path::new("1.jpg"), false).is_none());
        assert!(other.is_cancelled());
    }

    #[test]
    fn one_reduced_neighbor_can_resume_without_keeping_the_reverse_job() {
        let reverse = Cancel::default();
        let mut batch = Preload::default();
        for (name, cancel, reduced_fit) in [
            ("2.jpg", Cancel::default(), true),
            ("0.jpg", reverse.clone(), false),
        ] {
            batch.items.push(Neighbor {
                path: name.into(),
                job: Job {
                    task: Task::ready(()),
                    cancel,
                },
                preview_only: false,
                reduced_fit,
                probe: Arc::default(),
            });
        }
        assert!(!batch.can_resume(Path::new("2.jpg")));
        for item in &batch.items {
            assert!(item.probe.set(Probe::Started(item.path.clone())).is_ok());
        }
        assert!(batch.can_resume(Path::new("2.jpg")));
        assert!(!batch.can_resume(Path::new("0.jpg")));
        assert!(batch.promote(Path::new("2.jpg"), true).is_some());
        assert!(batch.items.is_empty());
        assert!(reverse.is_cancelled());
    }

    #[test]
    fn rapid_browsing_looks_forward_but_never_past_nonwrapping_ends() {
        let mut catalog = lumaview::catalog::Catalog::default();
        let photo = |n| PathBuf::from(format!("{n}.jpg"));
        catalog.apply((0..5).map(|n| (photo(n), true)));
        catalog.select(3);
        assert_eq!(
            neighbor_paths(&catalog, false, true, 0),
            [photo(4), photo(2)]
        );
        assert_eq!(
            neighbor_paths(&catalog, false, true, 2),
            [photo(4), photo(0)]
        );
        assert_eq!(neighbor_paths(&catalog, false, false, 2), [photo(4)]);
        assert_eq!(
            neighbor_paths(&catalog, true, true, 2),
            [photo(2), photo(1)]
        );
        catalog.select(0);
        assert!(neighbor_paths(&catalog, true, false, 2).is_empty());
        assert_eq!(
            neighbor_paths(&catalog, true, true, 2),
            [photo(4), photo(3)]
        );
    }

    #[test]
    fn two_forward_slots_require_consecutive_jpegs_and_room_to_continue() {
        let mut catalog = lumaview::catalog::Catalog::default();
        let files = ["1.jpg", "2.JPEG", "3.jpe", "4.png", "5.jfif"].map(PathBuf::from);
        catalog.apply(files.iter().cloned().map(|path| (path, true)));
        let pair = |a: usize, b: usize| vec![files[a].as_path(), files[b].as_path()];
        catalog.select(0);
        assert_eq!(preload_paths(&catalog, false, true, 2), (pair(1, 2), true));
        assert_eq!(preload_paths(&catalog, false, true, 0), (pair(1, 4), false));
        catalog.select(1);
        assert_eq!(preload_paths(&catalog, false, true, 2), (pair(2, 0), false));
        catalog.select(2);
        assert_eq!(preload_paths(&catalog, true, false, 2), (pair(1, 0), true));
        catalog.select(4);
        assert_eq!(preload_paths(&catalog, false, true, 2), (pair(0, 1), true));
        assert_eq!(
            preload_paths(&catalog, false, false, 2),
            (vec![files[3].as_path()], false)
        );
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
    fn deeper_probes_require_spare_capacity_and_a_rapid_small_jpeg() {
        let budget = 64 * MIB;
        let active = MAX_PARALLEL_PREVIEW_BYTES;
        assert_eq!(jpeg_distance(true, 2, budget, active, SMALL_JPEG_EDGE), 5);
        assert_eq!(
            jpeg_distance(true, 2, budget, active, SMALL_JPEG_EDGE + 1),
            2
        );
        assert_eq!(jpeg_distance(true, 2, budget, active + 1, 640), 0);
        assert_eq!(jpeg_distance(true, 2, budget - 1, active, 640), 0);
        assert_eq!(jpeg_distance(true, 1, budget, active, 640), 0);
        assert_eq!(jpeg_distance(false, 2, budget, active, 640), 0);
    }

    #[test]
    fn extended_lookahead_obeys_order_wrap_format_and_missing_selection() {
        let mut catalog = lumaview::catalog::Catalog::default();
        let file = |i| PathBuf::from(format!("{i}.jpg"));
        catalog.apply((0..8).map(|i| (file(i), true)));
        catalog.select(6);
        assert_eq!(
            neighbor_paths(&catalog, false, true, LOOKAHEAD),
            [7, 0, 1, 2, 3].map(file)
        );
        assert_eq!(neighbor_paths(&catalog, false, false, LOOKAHEAD), [file(7)]);
        catalog.select(1);
        assert_eq!(
            neighbor_paths(&catalog, true, true, LOOKAHEAD),
            [0, 7, 6, 5, 4].map(file)
        );
        catalog.apply([(PathBuf::from("3.png"), true)]);
        assert_eq!(
            neighbor_paths(&catalog, false, false, LOOKAHEAD),
            [file(2), file(3)]
        );
        catalog.locate(Path::new("1a.jpg"));
        let (adjacent, directional) = preload_paths(&catalog, false, true, LOOKAHEAD);
        assert!(!directional);
        assert_eq!(adjacent, [file(2), file(1)]);
        let mut short = lumaview::catalog::Catalog::default();
        short.apply((0..3).map(|i| (file(i), true)));
        assert_eq!(
            neighbor_paths(&short, true, true, LOOKAHEAD),
            [file(2), file(1)]
        );
    }
}
