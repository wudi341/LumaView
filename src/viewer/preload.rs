//! At rest, preload both neighbors. When fast paging through large JPEGs,
//! keep two in the travel direction with an independent, restricted slot.
use super::{
    Photo, Viewer,
    loader::{Job, fetch_on, viewport},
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
}

/// The next request may target a file already being decoded. Hand its
/// cancellation guard to the foreground instead of throwing away that work.
struct Neighbor {
    path: PathBuf,
    job: Job,
    started: Arc<AtomicBool>,
    preview_only: bool,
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
        self.directional
            && self
                .items
                .iter()
                .any(|item| item.path == path && item.started.load(Ordering::Acquire))
    }

    fn take(&mut self, path: &Path) -> Option<Neighbor> {
        let index = self.items.iter().position(|n| n.path == path)?;
        Some(self.items.swap_remove(index))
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
            && self.bytes >= 4 * MIB as u64
            && self.dimensions.0.max(self.dimensions.1) > 4096
    }
}

fn navigation_request(pixels: [u32; 2], path: &Path, rapid: bool) -> Request {
    let mut request = Request::fit(pixels);
    // Limit only transient images while paging. The current image returns
    // to the native fit resolution after the last navigation event.
    if rapid && lumaview::catalog::jpeg_path(path) {
        request.edge = request.edge.min(request.edge.div_ceil(2).max(1024));
    }
    request
}

impl Viewer {
    pub(super) fn request_for_step(
        &self,
        path: &Path,
        window: &Window,
        cx: &Context<Self>,
    ) -> Request {
        let rapid = self.paging.active()
            && self.reference.is_none()
            && Preferences::get(cx).start_size != StartSize::Original
            && self.display.as_ref().is_some_and(|d| d.photo.large_jpeg());
        navigation_request(viewport(window), path, rapid)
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
        let ahead = large
            && self.paging.active()
            && count == 2
            && budget >= 64 * MIB
            && active <= MAX_PARALLEL_PREVIEW_BYTES
            && *MULTICORE
            && display.photo.format == decode::Format::Raster(image::ImageFormat::Jpeg);
        let paths = neighbor_paths(&self.catalog, self.backward, prefs.wrap, ahead);
        let mut warm = Preload {
            directional: ahead,
            ..Default::default()
        };
        for (i, path) in paths.into_iter().take(count).enumerate() {
            if ahead
                && i == 0
                && let Some(item) = previous.take(&path)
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
            let delay = if ahead {
                0
            } else if large {
                18
            } else {
                65
            };
            let timer = cx
                .background_executor()
                .timer(Duration::from_millis(delay + if i == 1 { 5 } else { 0 }));
            let task = cx.background_spawn(async move {
                timer.await;
                active.store(true, Ordering::Release);
                let _ = fetch_on(source, &request, preview_only).await;
            });
            warm.items.push(Neighbor {
                path,
                started,
                preview_only,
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
    fn rapid_jpeg_navigation_preserves_fit_bounds_and_other_formats() {
        let file = Path::new("picture.JPG");
        let edge = |size, rapid| navigation_request(size, file, rapid).output_edge(8192, 5462);
        assert_eq!(edge([980, 680], true), 980);
        assert_eq!(edge([1960, 1360], false), 1960);
        assert_eq!(edge([1960, 1360], true), 1024);
        assert_eq!(edge([3840, 2160], true), 1920);
        assert_eq!(edge([1280, 400], true), 600);
        let request = navigation_request([1960, 1360], Path::new("wide.png"), true);
        assert_eq!(request.output_edge(8192, 5462), 1960);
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
    fn preload_reserves_current_pixels_before_adjacent_files() {
        assert_eq!(preload_plan(64, 12, 2), Some((2, 26)));
        assert_eq!(preload_plan(64, 26, 2), Some((1, 32)));
        assert_eq!(preload_plan(64, 40, 2), None);
        assert_eq!(preload_plan(64, 12, 0), None);
        assert_eq!(preload_plan(64, 12, 1), Some((1, 32)));
    }
}
