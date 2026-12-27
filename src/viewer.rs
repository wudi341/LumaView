#[cfg(feature = "native-session")]
pub(crate) mod acceptance;
mod actions;
mod browse;
mod comparison;
mod controls;
mod filmstrip;
mod input;
mod loader;
mod menu;
mod preload;
mod render;
mod watch;

pub(crate) use browse::Opening;

use crate::preferences::Preferences;
use gpui::{Context, FocusHandle, Image, ImageFormat, RenderImage, Task, Window};
use lumaview::{
    catalog::Catalog,
    decode::Decoded,
    geometry::{Space, View},
    transform::Transform,
};
use std::{path::PathBuf, sync::Arc};

const PAGING_INTERVAL: std::time::Duration = std::time::Duration::from_millis(350);

/// Immutable decoded source. Retained while a display transform is active.
#[derive(Clone)]
struct Photo {
    base: Arc<RenderImage>,
    metadata: Option<Arc<lumaview::metadata::Summary>>,
    dimensions: (u32, u32),
    format: lumaview::decode::Format,
    color: lumaview::decode::ColorStatus,
    bytes: u64,
    stamp: Option<loader::Stamp>,
    allocated: usize,
    scaling: lumaview::decode::Scaling,
}

impl From<Decoded> for Photo {
    fn from(decoded: Decoded) -> Self {
        let fields = decoded.metadata.as_ref().map_or(0, |items| {
            items.capacity() * std::mem::size_of::<(lumaview::metadata::Field, String)>()
                + items
                    .iter()
                    .map(|(_, value)| value.capacity())
                    .sum::<usize>()
        });
        Self {
            metadata: decoded.metadata.map(Arc::new),
            allocated: fields
                + decoded
                    .frames
                    .iter()
                    .map(|frame| frame.buffer().as_raw().capacity())
                    .sum::<usize>(),
            stamp: None,
            base: Arc::new(RenderImage::new(decoded.frames)),
            dimensions: decoded.dimensions,
            format: decoded.format,
            color: decoded.color,
            scaling: decoded.scaling,
            bytes: decoded.file_bytes,
        }
    }
}

#[derive(Clone)]
struct Detail {
    region: lumaview::region::Region,
    pixels: Arc<RenderImage>,
}

#[derive(Clone)]
struct Displayed {
    detail: Option<Detail>,
    photo: Photo,
    pixels: Arc<RenderImage>,
    applied: Transform,
    frame: usize,
}

impl Displayed {
    fn new(photo: Photo) -> Self {
        Self {
            detail: None,
            pixels: photo.base.clone(),
            photo,
            applied: Transform::default(),
            frame: 0,
        }
    }
    fn dimensions(&self) -> (u32, u32) {
        self.applied.dimensions(self.photo.dimensions)
    }

    fn visible_detail(
        &self,
        placement: lumaview::geometry::Placement,
        space: Space,
    ) -> Option<&Detail> {
        let detail = self.detail.as_ref()?;
        let visible = lumaview::region::Region::visible(placement, space, 0)?;
        detail.region.contains(visible).then_some(detail)
    }
}

#[derive(Default)]
struct Jobs {
    picker: Option<Task<()>>,
    scan: Option<Task<()>>,
    watch: Option<Task<()>>,
    load: Option<Task<()>>,
    opening_label: Option<Task<()>>,
    thumbnails: Option<loader::Job>,
    transform: Option<loader::Job>,
    refine: Option<loader::Job>,
    reference: Option<loader::Job>,
    warm: Option<preload::Preload>,
    animation: Option<Task<()>>,
    notice: Option<Task<()>>,
    hide: Option<Task<()>>,
    slide: Option<Task<()>>,
    copy: Option<Task<()>>,
    metadata: Option<Task<()>>,
}

pub struct Viewer {
    focus: FocusHandle,
    logo: Arc<Image>,
    path: Option<PathBuf>,
    catalog: Catalog,
    display: Option<Displayed>,
    reference: Option<comparison::Reference>,
    strip: bool,
    thumbnails: std::collections::HashMap<PathBuf, Option<Arc<RenderImage>>>,
    transform: Transform,
    view: View,
    drag: Option<[f32; 2]>,
    external_paths: Vec<PathBuf>,
    jobs: Jobs,
    scanning: Option<usize>,
    error: Option<String>,
    info: bool,
    metadata: Option<Arc<lumaview::metadata::Summary>>,
    slideshow: bool,
    resume_animation: bool,
    notice: Option<String>,
    controls: bool,
    over_controls: bool,
    last_motion: std::time::Instant,
    fade: Option<std::time::Instant>,
    popup: Option<menu::Popup>,
    menu_scroll: gpui::ScrollHandle,
    backward: bool,
    last_step: Option<std::time::Instant>,
    paging: preload::Paging,
}

impl Viewer {
    pub fn new(opening: Option<Opening>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut previous = Preferences::snapshot(cx);
        let mut unavailable = Preferences::history_unavailable(cx);
        cx.observe_global_in::<Preferences>(window, move |this, window, cx| {
            let old = std::mem::replace(&mut previous, Preferences::snapshot(cx));
            let was_unavailable =
                std::mem::replace(&mut unavailable, Preferences::history_unavailable(cx));
            if !previous.prefetch {
                this.jobs.warm = None;
            } else if !old.prefetch
                || old.wrap != previous.wrap
                || old.cache_mib != previous.cache_mib
            {
                this.prefetch(window, cx);
            }
            if this.popup.is_some() {
                this.refresh_recent_menu(
                    old.history != previous.history || old.recent != previous.recent,
                    window,
                    cx,
                );
            }
            if (unavailable != was_unavailable && (this.popup.is_some() || this.display.is_none()))
                || Preferences::redraw_viewer(
                    &old,
                    &previous,
                    this.display.is_none(),
                    this.popup.is_some(),
                )
            {
                cx.notify();
            }
        })
        .detach();
        cx.observe_window_visibility(window, |this, visibility, window, cx| {
            if visibility.is_visible() {
                if this.resume_animation && this.jobs.load.is_none() {
                    this.play(window, cx);
                }
                this.schedule_slide(window, cx);
                this.refine(window, cx);
                this.prefetch(window, cx);
                this.refresh_thumbnails(window, cx);
                cx.notify();
            } else {
                this.resume_animation |= this.jobs.animation.take().is_some();
                this.jobs.slide = None;
                this.jobs.warm = None;
                this.jobs.thumbnails = None;
                this.jobs.refine = None;
                this.jobs.reference = None;
                this.jobs.hide = None;
                this.controls = false;
                this.fade = None;
                this.over_controls = false;
            }
        })
        .detach();
        // Skip the first activation. Installation already loaded the file.
        let mut returning = false;
        cx.observe_window_activation(window, move |this, window, cx| {
            if !window.is_window_active() {
                returning = true;
                this.popup = None;
            } else if std::mem::take(&mut returning) {
                Preferences::refresh_history(cx);
            }
            cx.notify();
        })
        .detach();
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        cx.observe_window_bounds(window, |this, window, cx| {
            this.refine(window, cx);
            this.refresh_thumbnails(window, cx);
            Preferences::remember_bounds(window, cx);
        })
        .detach();
        window.on_window_should_close(cx, |window, cx| {
            Preferences::remember_bounds(window, cx);
            true
        });
        let mut viewer = Self {
            focus,
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/lumaview-192.png").to_vec(),
            )),
            catalog: Catalog::default(),
            path: None,
            display: None,
            reference: None,
            strip: false,
            thumbnails: Default::default(),
            transform: Transform::default(),
            view: View::default(),
            drag: None,
            external_paths: Vec::new(),
            jobs: Jobs::default(),
            scanning: None,
            error: None,
            info: false,
            metadata: None,
            slideshow: false,
            resume_animation: false,
            notice: None,
            controls: false,
            over_controls: false,
            fade: None,
            popup: None,
            menu_scroll: Default::default(),
            last_motion: std::time::Instant::now(),
            backward: false,
            last_step: None,
            paging: preload::Paging::Idle,
        };
        if let Some(opening) = opening {
            viewer.begin(opening, window, cx);
        }
        viewer
    }

    fn space(&self, window: &Window) -> Option<Space> {
        let (w, h) = self.display.as_ref()?.dimensions();
        let area = window.viewport_size();
        Some(Space {
            viewport: [
                self.pane_width(window),
                (f32::from(area.height) - self.strip_height()).max(1.),
            ],
            image: [w, h],
            dpi: window.scale_factor(),
        })
    }
}

pub fn cache_budget(mib: u32) {
    loader::set_budget(mib);
}
