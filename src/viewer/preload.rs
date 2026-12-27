//! At rest, preload both neighbors. During a JPEG run, use the second
//! slot in the travel direction. A small image can precede a large one.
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
    sync::{
        Arc, LazyLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

const MIB: usize = 1024 * 1024;
const SMALL_JPEG_EDGE: u32 = 1024;
const SMALL_FILE_BYTES: u64 = 256 * 1024;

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

/// The next request may target a file already being decoded. Hand its
/// cancellation guard to the foreground instead of throwing away that work.
struct Neighbor {
    path: PathBuf,
    job: Job,
    started: Arc<AtomicBool>,
    preview_only: bool,
    reduced_fit: bool,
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
        // A single reduced fit can bridge one pause too. Only two-ahead
        // batches may carry another job across a step in promote().
        self.items.iter().any(|item| {
            (self.directional || item.reduced_fit)
                && item.path == path
                && item.started.load(Ordering::Acquire)
        })
    }

    fn take(&mut self, path: &Path) -> Option<Neighbor> {
        let index = self.items.iter().position(|n| n.path == path)?;
        Some(self.items.swap_remove(index))
    }

    // A skipped second job must not occupy the eager first slot when
    // the user advances. Let the regular worker start it immediately.
    fn carry(&mut self, path: &Path) -> Option<Neighbor> {
        if !self.directional {
            return None;
        }
        self.take(path)
            .filter(|item| item.started.load(Ordering::Acquire))
    }

    pub(super) fn promote(&mut self, path: &Path, continuous: bool) -> Option<Job> {
        let selected = self.take(path);
        if !self.directional || !continuous || selected.is_none() {
            self.items.clear();
        }
        // Do not make the foreground wait out a speculative delay.
        selected
            .filter(|n| n.started.load(Ordering::Acquire))
            .map(|n| n.job)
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

fn neighbor_paths(
    catalog: &lumaview::catalog::Catalog,
    backward: bool,
    wrap: bool,
    ahead: bool,
) -> Vec<PathBuf> {
    let (direction, other) = if backward {
        (Step::Previous, Step::Next)
    } else {
        (Step::Next, Step::Previous)
    };
    let first = catalog.target(direction, wrap);
    let second = if ahead {
        first
            .and_then(|index| {
                let last = catalog.len() - 1;
                match (backward, index) {
                    (true, 0) => wrap.then_some(last),
                    (true, _) => Some(index - 1),
                    (false, i) if i == last => wrap.then_some(0),
                    (false, _) => Some(index + 1),
                }
            })
            .filter(|i| Some(*i) != first && *i != catalog.index())
    } else {
        catalog.target(other, wrap).filter(|i| Some(*i) != first)
    };
    [first, second]
        .into_iter()
        .flatten()
        .filter_map(|i| catalog.at(i).map(PathBuf::from))
        .collect()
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
    Stamp::read(path)
        .ok()
        .filter(|stamp| stamp.size > SMALL_FILE_BYTES)
}

fn preload_paths(
    catalog: &lumaview::catalog::Catalog,
    backward: bool,
    wrap: bool,
    try_ahead: bool,
) -> (Vec<PathBuf>, bool) {
    if try_ahead {
        let paths = neighbor_paths(catalog, backward, wrap, true);
        if paths.len() == 2 && paths.iter().all(|p| lumaview::catalog::jpeg_path(p)) {
            return (paths, true);
        }
    }
    (neighbor_paths(catalog, backward, wrap, false), false)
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
        let try_ahead = self.paging_fit(cx)
            && count == 2
            && budget >= 64 * MIB
            && active <= MAX_PARALLEL_PREVIEW_BYTES
            && *MULTICORE
            && display.photo.format == decode::Format::Raster(image::ImageFormat::Jpeg);
        let (paths, ahead) = preload_paths(&self.catalog, self.backward, prefs.wrap, try_ahead);
        let mut warm = Preload {
            directional: ahead,
            ..Default::default()
        };
        for (i, path) in paths.into_iter().take(count).enumerate() {
            // The last neighbor can move from second to first even when the
            // next slot disappears at a non-wrapping end of the folder.
            if try_ahead
                && i == 0
                && let Some(item) = previous.carry(&path)
            {
                warm.items.push(item);
                continue;
            }
            // The nearer image may already occupy the extra slot. Use
            // the ordinary worker for the next one in that case.
            let preview_only =
                ahead && i == 1 && warm.items.first().is_some_and(|n| !n.preview_only);
            let allowance = if preview_only {
                per_image.min(MAX_PARALLEL_PREVIEW_BYTES)
            } else {
                per_image
            };
            let request = Request {
                preload_budget: Some(allowance),
                ..self.request_for_step(&path, window, cx)
            };
            let cancel = request.cancel.clone();
            let started = Arc::new(AtomicBool::new(false));
            let active = started.clone();
            let source = path.clone();
            let rapid_neighbor =
                !large && *MULTICORE && self.paging.eager_neighbor(i, display.photo.format, &path);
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
            let (w, h) = display.photo.dimensions;
            let check_size = ahead && i == 1 && w.max(h) <= SMALL_JPEG_EDGE;
            let task = cx.background_spawn(async move {
                timer.await;
                let stamp = if check_size {
                    if request.cancel.is_cancelled() {
                        return;
                    }
                    let Some(stamp) = check_second(&source) else {
                        return;
                    };
                    Some(stamp)
                } else {
                    None
                };
                active.store(true, Ordering::Release);
                let _ = fetch_on(source, &request, preview_only, stamp).await;
            });
            warm.items.push(Neighbor {
                path,
                started,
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
                    started: Arc::new(AtomicBool::new(true)),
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
        drop(file);
        assert!(check_second(&path).is_some_and(|stamp| stamp.size == SMALL_FILE_BYTES + 1));
        Ok(())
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
                    started: Arc::new(AtomicBool::new(started)),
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
            started: Arc::new(AtomicBool::new(started)),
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
                started: Arc::new(AtomicBool::new(false)),
            });
        }
        assert!(!batch.can_resume(Path::new("2.jpg")));
        for item in &batch.items {
            item.started.store(true, Ordering::Release);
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
            neighbor_paths(&catalog, false, true, false),
            [photo(4), photo(2)]
        );
        assert_eq!(
            neighbor_paths(&catalog, false, true, true),
            [photo(4), photo(0)]
        );
        assert_eq!(neighbor_paths(&catalog, false, false, true), [photo(4)]);
        assert_eq!(
            neighbor_paths(&catalog, true, true, true),
            [photo(2), photo(1)]
        );
        catalog.select(0);
        assert!(neighbor_paths(&catalog, true, false, true).is_empty());
        assert_eq!(
            neighbor_paths(&catalog, true, true, true),
            [photo(4), photo(3)]
        );
    }

    #[test]
    fn two_forward_slots_require_consecutive_jpegs_and_room_to_continue() {
        let mut catalog = lumaview::catalog::Catalog::default();
        let files = ["1.jpg", "2.JPEG", "3.jpe", "4.png", "5.jfif"].map(PathBuf::from);
        catalog.apply(files.iter().cloned().map(|path| (path, true)));
        let pair = |a: usize, b: usize| vec![files[a].clone(), files[b].clone()];
        catalog.select(0);
        assert_eq!(
            preload_paths(&catalog, false, true, true),
            (pair(1, 2), true)
        );
        assert_eq!(
            preload_paths(&catalog, false, true, false),
            (pair(1, 4), false)
        );
        catalog.select(1);
        assert_eq!(
            preload_paths(&catalog, false, true, true),
            (pair(2, 0), false)
        );
        catalog.select(2);
        assert_eq!(
            preload_paths(&catalog, true, false, true),
            (pair(1, 0), true)
        );
        catalog.select(4);
        assert_eq!(
            preload_paths(&catalog, false, true, true),
            (pair(0, 1), true)
        );
        assert_eq!(
            preload_paths(&catalog, false, false, true),
            (vec![files[3].clone()], false)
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
}
