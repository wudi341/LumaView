//! A moving, bounded set of thumbnails. No per-entry UI for an entire folder.
use super::{
    Viewer,
    loader::{self, Job},
};
use crate::ui::{Icon, Ui};
use gpui::{
    Context, Div, ObjectFit, ScrollDelta, ScrollEvent, Window, div, img, prelude::*, px, rgb, rgba,
};
use lumaview::{catalog::Step, decode::Cancel};
use std::{ops::Range, time::Duration};

const HEIGHT: f32 = 78.;
const CELL: f32 = 72.;

impl Viewer {
    pub(super) fn strip_height(&self) -> f32 {
        if self.strip && !self.catalog.is_empty() {
            HEIGHT
        } else {
            0.
        }
    }

    fn visible(&self, window: &Window) -> Range<usize> {
        let width = f32::from(window.viewport_size().width);
        let count = (((width - 24.) / CELL) as usize).clamp(1, 13);
        self.catalog.visible(count)
    }

    pub(super) fn clear_thumbnails(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.thumbnails = None;
        for (_, pixels) in self.thumbnails.drain() {
            if let Some(image) = pixels {
                cx.drop_image(image, Some(window));
            }
        }
    }

    pub(super) fn refresh_thumbnails(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.thumbnails = None;
        if !self.strip || self.catalog.is_empty() {
            self.clear_thumbnails(window, cx);
            return;
        }
        let mut range: Vec<_> = self.visible(window).collect();
        self.thumbnails.retain(|path, item| {
            if range.iter().any(|&i| self.catalog.at(i) == Some(path)) {
                return true;
            }
            if let Some(pixels) = item.take() {
                cx.drop_image(pixels, Some(window));
            }
            false
        });
        range.sort_unstable_by_key(|&i| i.abs_diff(self.catalog.index()));
        let missing: Vec<_> = range
            .into_iter()
            .filter_map(|i| self.catalog.at(i))
            .filter(|path| !self.thumbnails.contains_key(*path))
            .map(|p| p.to_owned())
            .collect();
        if !window.is_visible() || missing.is_empty() || self.jobs.load.is_some() {
            return;
        }
        let cancel = Cancel::default();
        let token = cancel.clone();
        let delay = cx.background_executor().timer(Duration::from_millis(85));
        let task = cx.spawn_in(window, async move |view, cx| {
            delay.await;
            for path in missing {
                if token.is_cancelled() {
                    break;
                }
                let work = loader::thumbnail(path.clone(), token.clone());
                let result = cx.background_spawn(work).await.ok();
                if view
                    .update(cx, |this, cx| {
                        this.thumbnails.insert(path, result);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        self.jobs.thumbnails = Some(Job {
            _completion: task,
            cancel,
        });
    }

    pub(super) fn thumbnails(&self, ui: Ui, window: &Window, cx: &mut Context<Self>) -> Div {
        let mut strip = div()
            .absolute()
            .bottom_0()
            .left_0()
            .w_full()
            .h(px(HEIGHT))
            .border_t_1()
            .border_color(rgb(ui.edge))
            .bg(rgb(ui.panel))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                let (x, y) = match event.delta {
                    ScrollDelta::Lines(l) => (l.x, l.y),
                    ScrollDelta::Pixels(p) => (f32::from(p.x), f32::from(p.y)),
                };
                let delta = if x.abs() > y.abs() { x } else { y };
                if delta != 0. {
                    this.step(
                        if delta > 0. {
                            Step::Previous
                        } else {
                            Step::Next
                        },
                        window,
                        cx,
                    );
                }
                cx.stop_propagation();
            }));
        for index in self.visible(window) {
            let Some(path) = self.catalog.at(index) else {
                continue;
            };
            let selected = !self.catalog.is_missing() && index == self.catalog.index();
            let mut cell = div()
                .id(("thumbnail", index))
                .role(gpui::Role::Button)
                .aria_label(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                )
                .aria_selected(selected)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(self.catalog.len())
                .relative()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .w(px(CELL - 6.))
                .h(px(56.))
                .rounded(px(7.))
                .border_2()
                .border_color(rgb(if selected { ui.accent } else { ui.edge }))
                .overflow_hidden()
                .bg(rgb(ui.bg))
                .hover(move |s| s.border_color(rgb(ui.accent)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(path) = this.catalog.select(index) {
                        this.load(path, window, cx);
                    }
                }));
            if let Some(Some(pixels)) = self.thumbnails.get(path) {
                cell = cell.child(
                    img(pixels.clone())
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                );
            } else {
                cell = cell.child(Icon::Image.draw(ui.muted, 17.));
            }
            strip = strip.child(
                cell.child(
                    div()
                        .absolute()
                        .bottom(px(1.))
                        .right(px(1.))
                        .rounded(px(4.))
                        .bg(rgba(0x161625c9))
                        .text_color(rgb(0xffffff))
                        .text_size(px(10.))
                        .px(px(4.))
                        .child((index + 1).to_string()),
                ),
            );
        }
        strip
    }
}
