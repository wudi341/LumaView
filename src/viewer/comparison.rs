//! Freeze the reference frame on the left. Navigation, animation, file
//! operations and transforms continue to target the right-hand photo.
use super::{Displayed, Viewer};
use crate::ui::Ui;
use gpui::{Context, Div, Window, div, prelude::*, px, rgb};
use lumaview::{
    catalog::Step,
    geometry::{Space, Zoom},
};
use std::path::PathBuf;

pub(super) struct Reference {
    pub display: Displayed,
    pub path: PathBuf,
    pending_picker: bool,
}

impl Viewer {
    pub(super) fn pane_width(&self, window: &Window) -> f32 {
        let width = f32::from(window.viewport_size().width);
        if self.reference.is_some() {
            ((width - 1.) / 2.).floor().max(1.)
        } else {
            width
        }
    }

    pub(super) fn pane_point(&self, window: &Window, mut point: [f32; 2]) -> [f32; 2] {
        let first = self.pane_width(window);
        if self.reference.is_some() && point[0] > first {
            point[0] -= first + 1.;
        }
        point
    }

    pub(super) fn toggle_compare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.reference = None;
        if let Some(reference) = self.reference.take() {
            let old = reference.display;
            cx.drop_image(old.pixels, Some(window));
            if let Some(detail) = old.detail {
                cx.drop_image(detail.pixels, Some(window));
            }
            self.view.reset(Zoom::Auto);
            self.refine(window, cx);
            cx.notify();
            return;
        }
        if self.jobs.load.is_some() {
            return;
        }
        let (Some(display), Some(path)) = (&self.display, &self.path) else {
            return;
        };
        let target = self
            .catalog
            .target(Step::Next, false)
            .or_else(|| self.catalog.target(Step::Previous, false));
        self.reference = Some(Reference {
            display: display.clone(),
            path: path.clone(),
            pending_picker: target.is_none(),
        });
        self.view.reset(Zoom::Auto);
        self.info = false;
        if let Some(path) = target.and_then(|i| self.catalog.select(i)) {
            self.load(path, window, cx);
        } else {
            self.pick(false, window, cx);
        }
        cx.notify();
    }

    pub(super) fn cancel_comparison_pick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.reference.as_ref().is_some_and(|p| p.pending_picker) {
            self.toggle_compare(window, cx);
        }
    }

    pub(super) fn accepted_file(&mut self) {
        if let Some(reference) = &mut self.reference {
            reference.pending_picker = false;
        }
    }

    pub(super) fn reference_space(&self, space: Space) -> Option<Space> {
        let (w, h) = self.reference.as_ref()?.display.dimensions();
        Some(Space {
            image: [w, h],
            ..space
        })
    }

    pub(super) fn captions(&self, ui: Ui, space: Space) -> Div {
        let mut layer = div().absolute().inset_0();
        let Some(reference) = &self.reference else {
            return layer;
        };
        let width = space.viewport[0];
        layer = layer.child(
            div()
                .absolute()
                .top_0()
                .left(px(width))
                .w(px(1.))
                .h(px(space.viewport[1]))
                .bg(rgb(ui.edge)),
        );
        for (letter, origin, path) in [
            ("A", 0., Some(&reference.path)),
            ("B", width + 1., self.path.as_ref()),
        ] {
            let Some(path) = path else { continue };
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            layer = layer.child(
                ui.surface()
                    .absolute()
                    .left(px(origin + 12.))
                    .top(px(12.))
                    .max_w(px(width - 24.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(8.))
                    .text_xs()
                    .child(div().text_color(rgb(ui.accent)).child(letter))
                    .child(div().min_w_0().truncate().child(name)),
            );
        }
        layer
    }
}
