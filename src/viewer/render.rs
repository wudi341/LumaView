use super::{Viewer, input::coords};
use gpui::{
    Bounds, Context, CursorStyle, ExternalPaths, FontWeight, MouseButton, Window, canvas, div, img,
    point, prelude::*, px, rgb, rgba, size,
};

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .id("viewer")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .bg(rgb(0x17181c))
            .text_color(rgb(0xf2f3f7))
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::start_drag))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(Self::moved))
            .on_scroll(cx.listener(Self::scroll))
            .on_pinch(cx.listener(|this, event: &gpui::PinchEvent, window, cx| {
                if let Some(space) = this.space(window) {
                    this.view
                        .zoom_at(space, coords(event.position), 1. + event.delta);
                    this.refine(window, cx);
                    cx.notify();
                }
            }))
            // GPUI 0.3 suppresses hover after keyboard input. A platform
            // file drag does not reset that modality, so the normal drop
            // hitbox can be skipped even when submission is inside the view.
            .on_drag_move(
                cx.listener(|this, event: &gpui::DragMoveEvent<ExternalPaths>, _, cx| {
                    this.external_path = event.drag(cx).paths().first().cloned();
                }),
            )
            .on_file_drop_exit(cx.listener(|this, _, _, _| this.external_path = None))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, window, cx| {
                    let area = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
                    if cx.has_active_drag()
                        && area.contains(&event.position)
                        && let Some(path) = this.external_path.take()
                    {
                        this.open(path, window, cx);
                        cx.stop_propagation();
                    }
                }),
            )
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.external_path = None;
                if let Some(path) = paths.0.first() {
                    this.open(path.clone(), window, cx);
                }
            }));

        if let (Some(display), Some(space)) = (&self.display, self.space(window)) {
            let placement = self.view.place(space);
            let [x, y] = placement.origin;
            let [w, h] = placement.extent;
            let frame = display.frame;
            let pixels = display.pixels.clone();
            let detail = display.detail.as_ref().map(|d| {
                let dx = w / space.image[0] as f32;
                let dy = h / space.image[1] as f32;
                let r = d.region;
                let pos = point(px(x + r.x as f32 * dx), px(y + r.y as f32 * dy));
                let extent = size(px(r.width as f32 * dx), px(r.height as f32 * dy));
                (Bounds::new(pos, extent), d.pixels.clone())
            });
            root = root
                .cursor(if self.drag.is_some() {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let target = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
                            if let Err(e) = window.paint_image(
                                bounds,
                                target,
                                Default::default(),
                                pixels,
                                frame,
                                false,
                            ) {
                                eprintln!("Image rendering failed: {e}");
                            }
                            if let Some((region, texture)) = detail {
                                let _ = window.paint_image(
                                    bounds,
                                    region,
                                    Default::default(),
                                    texture,
                                    0,
                                    false,
                                );
                            }
                        },
                    )
                    .size_full(),
                );
            if self.info {
                let photo = &display.photo;
                let (w, h) = display.dimensions();
                root = root.child(
                    div()
                        .absolute()
                        .top(px(18.))
                        .right(px(18.))
                        .rounded(px(12.))
                        .bg(rgba(0x1b1c22ed))
                        .border_1()
                        .border_color(rgba(0xffffff1a))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .text_sm()
                        .child(format!("{:?}   ·   {} × {}", photo.format, w, h))
                        .child(format!(
                            "{:.1} KiB   ·   {:.0}%",
                            photo.bytes as f64 / 1024.,
                            placement.scale * 100.
                        ))
                        .when(display.pixels.frame_count() > 1, |panel| {
                            panel.child(format!(
                                "Frame {} / {}",
                                frame + 1,
                                display.pixels.frame_count()
                            ))
                        }),
                );
            }
        } else if self.jobs.load.is_some() || self.scanning.is_some() {
            let label = match self.scanning {
                Some(n) if n > 0 => format!("Scanning folder…  {n}"),
                _ => "Opening…".into(),
            };
            root = root.child(div().text_sm().text_color(rgb(0xb4b6c2)).child(label));
        } else {
            let shortcut = if cfg!(target_os = "macos") {
                "⌘ O"
            } else {
                "Ctrl O"
            };
            root = root
                .child(img(self.logo.clone()).size(px(88.)))
                .child(
                    div()
                        .mt(px(14.))
                        .text_size(px(30.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("LumaView"),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .text_sm()
                        .text_color(rgb(0xa5a7b3))
                        .child("Drop an image or folder here"),
                )
                .child(
                    div()
                        .id("open")
                        .mt(px(26.))
                        .rounded(px(9.))
                        .bg(rgb(0xb4afff))
                        .text_color(rgb(0x181632))
                        .flex()
                        .items_center()
                        .gap(px(18.))
                        .px(px(18.))
                        .h(px(40.))
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(0xc8c4ff)))
                        .active(|s| s.bg(rgb(0xa39df3)))
                        .child("Open image")
                        .child(div().text_xs().text_color(rgb(0x4c4975)).child(shortcut))
                        .on_click(cx.listener(|this, _, window, cx| this.pick(false, window, cx))),
                )
                .child(
                    div()
                        .id("folder")
                        .mt_2()
                        .px_3()
                        .py_2()
                        .text_sm()
                        .cursor_pointer()
                        .text_color(rgb(0xb9b8c9))
                        .hover(|s| s.text_color(rgb(0xffffff)))
                        .child("Open folder")
                        .on_click(cx.listener(|this, _, window, cx| this.pick(true, window, cx))),
                );
        }
        root.when_some(self.error.clone(), |root, error| {
            root.child(
                div()
                    .absolute()
                    .bottom(px(22.))
                    .text_color(rgb(0xffb6a4))
                    .text_sm()
                    .px_4()
                    .child(error),
            )
        })
    }
}
