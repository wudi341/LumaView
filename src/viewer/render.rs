use super::{Viewer, input::coords, menu::Page};
use crate::{preferences::Preferences, ui::Ui};
use gpui::{
    Bounds, Context, CursorStyle, ExternalPaths, MouseButton, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};

impl Viewer {
    pub(super) fn sync_menu(&self, window: &Window, cx: &mut Context<Self>) {
        if cfg!(target_os = "macos") {
            use lumaview::catalog::Step;
            let wrap = Preferences::get(cx).wrap;
            crate::native_menu::update(
                crate::native_menu::State {
                    image: self.display.is_some() && self.jobs.load.is_none(),
                    file: self.path.is_some(),
                    previous: self.catalog.target(Step::Previous, wrap).is_some(),
                    next: self.catalog.target(Step::Next, wrap).is_some(),
                    animated: self
                        .display
                        .as_ref()
                        .is_some_and(|display| display.pixels.frame_count() > 1),
                    playing: self.jobs.animation.is_some(),
                    fullscreen: window.is_fullscreen(),
                    info: self.info,
                    compare: self.reference.is_some(),
                    strip: self.strip,
                    slideshow: self.slideshow,
                    ..Default::default()
                },
                window,
                cx,
            );
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Ui::get(window, cx);
        let checker = Preferences::get(cx).checker;
        let file_error = self
            .path
            .as_deref()
            .zip(self.error.as_deref())
            .filter(|_| self.display.is_none());
        self.sync_menu(window, cx);
        let mut root = div()
            .id("viewer")
            .role(gpui::Role::Group)
            .aria_label("LumaView")
            .tab_group()
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .bg(rgb(ui.bg))
            .text_color(rgb(ui.ink))
            .on_action(
                cx.listener(|this, action: &crate::native_menu::Invoke, window, cx| {
                    this.run(action.command, window, cx)
                }),
            )
            .on_action(|_: &crate::native_menu::Minimize, window, _| window.minimize_window())
            .capture_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.show_menu(Page::Main, coords(event.position), cx);
                }),
            )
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
            // The normal pinch handler requires hover. GPUI suppresses
            // hover after a keystroke until the pointer moves, even when
            // a trackpad supplies a valid magnify gesture at that point.
            .capture_pinch(cx.listener(|this, event: &gpui::PinchEvent, window, cx| {
                let [x, y] = coords(event.position);
                if this.popup.is_none()
                    && !this.over_controls
                    && event.delta != 0.
                    && let Some(space) = this.space(window)
                    && (0.0..f32::from(window.viewport_size().width)).contains(&x)
                    && (0.0..space.viewport[1]).contains(&y)
                {
                    this.view
                        .zoom_at(space, this.pane_point(window, [x, y]), 1. + event.delta);
                    this.refine(window, cx);
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            // GPUI 0.3 suppresses hover after keyboard input. A platform
            // file drag does not reset that modality, so the normal drop
            // hitbox can be skipped even when submission is inside the view.
            .on_drag_move(
                cx.listener(|this, event: &gpui::DragMoveEvent<ExternalPaths>, _, cx| {
                    let paths = event.drag(cx).paths();
                    let paths = &paths[..paths.len().min(crate::MAX_OPEN)];
                    if this.external_paths != paths {
                        this.external_paths = paths.to_vec();
                    }
                }),
            )
            .on_file_drop_exit(cx.listener(|this, _, _, _| this.external_paths.clear()))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, window, cx| {
                    let area = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
                    if cx.has_active_drag()
                        && area.contains(&event.position)
                        && !this.external_paths.is_empty()
                    {
                        let paths = std::mem::take(&mut this.external_paths);
                        this.open_group(paths, window, cx);
                        cx.stop_propagation();
                    }
                }),
            )
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.external_paths.clear();
                let paths = paths
                    .paths()
                    .iter()
                    .take(crate::MAX_OPEN)
                    .cloned()
                    .collect();
                this.open_group(paths, window, cx);
            }));

        if let (Some(display), Some(space)) = (&self.display, self.space(window)) {
            let placement = self.view.place(space);
            let main = display.clone();
            // Keep painting the old image while a request is in flight, but
            // only acknowledge the new index after its pixels were loaded.
            let ready = self.jobs.load.is_none() && self.scanning.is_none();
            let index = self.catalog.index();
            let count = self.catalog.len();
            let reference = self
                .reference
                .as_ref()
                .map(|r| r.display.clone())
                .zip(self.reference_space(space));
            let view = self.view;
            root = root
                .cursor(if self.drag.is_some() {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, window, cx| {
                            let mut left = 0.;
                            if let Some((photo, other)) = reference {
                                let _ = paint_photo(&photo, view, other, 0., checker, ui, window);
                                left = space.viewport[0] + 1.;
                            }
                            if paint_photo(&main, view, space, left, checker, ui, window) {
                                crate::diagnostics::Check::submitted(
                                    main.dimensions(),
                                    &main.pixels,
                                    window,
                                    cx,
                                );
                                if ready {
                                    crate::diagnostics::Gallery::submitted(
                                        index,
                                        count,
                                        main.dimensions(),
                                        window,
                                        cx,
                                    );
                                }
                            }
                        },
                    )
                    .size_full(),
                );
            if self.reference.is_some() {
                root = root.child(self.captions(ui, space));
            }
            if self.strip_height() > 0. {
                root = root.child(self.thumbnails(ui, window, cx));
            }
            if self.info && self.jobs.load.is_none() {
                root = root.child(self.info_panel(ui, display, placement, window, cx));
            }
            let opacity = if let Some(start) = self.fade {
                let progress = (start.elapsed().as_secs_f32() / 0.15).min(1.);
                if progress >= 1. {
                    self.fade = None;
                    self.controls = false;
                } else {
                    window.request_animation_frame();
                }
                1. - progress
            } else {
                1.
            };
            if self.controls && self.popup.is_none() && opacity > 0. {
                root = root.child(
                    self.toolbar(ui, display, placement.scale, window, cx)
                        .opacity(opacity),
                );
            }
        } else if self.jobs.load.is_some() || self.scanning.is_some() {
            if self.jobs.opening_label.is_none() {
                let label = match self.scanning {
                    Some(n) if n > 0 => {
                        format!("{}  {n}", ui.t("Scanning folder…", "正在扫描文件夹…"))
                    }
                    _ => ui.t("Opening…", "正在打开…").into(),
                };
                root = root.child(div().text_sm().text_color(rgb(ui.muted)).child(label));
            }
        } else if let Some((path, error)) = file_error {
            let message = if ui.zh { translate_error(error) } else { error };
            root = root
                .child(self.failed_file(path, message, ui, window, cx))
                .child(self.preferences_button(ui, cx));
            if self.strip_height() > 0. {
                root = root.child(self.thumbnails(ui, window, cx));
            }
        } else {
            root = root
                .child(self.welcome(ui, window, cx))
                .child(self.preferences_button(ui, cx));
        }
        if let Some(error) = &self.error {
            crate::diagnostics::failed(error, cx);
        }
        if file_error.is_none()
            && let Some(message) = self.error.as_deref().or(self.notice.as_deref())
        {
            let is_error = self.error.is_some();
            let message = if is_error && ui.zh {
                translate_error(message)
            } else {
                message
            };
            let top = self.display.is_some();
            root = root.child(
                ui.surface()
                    .absolute()
                    .px_4()
                    .py_2()
                    .rounded(px(9.))
                    .text_size(px(13.))
                    .when(top, |s| s.top(px(18.)))
                    .when(!top, |s| s.bottom(px(14.)))
                    .when(is_error, |s| s.text_color(rgb(ui.error)))
                    .child(message.to_owned()),
            );
        }
        if let Some(menu) = self.popup {
            root = root.child(self.menu(menu, ui, window, cx));
        }
        root
    }
}

fn translate_error(error: &str) -> &'static str {
    match error {
        "No supported images in this folder" => "此文件夹没有支持的图片",
        "Cannot read this folder" => "无法读取此文件夹",
        "Cannot access this file" | "Cannot open this file" => "无法打开文件，请检查路径与权限",
        "Unknown or unsupported image format" => "无法识别或暂不支持此图片格式",
        "HEIC decoding is not enabled in this build" => "此版本未启用 HEIC 解码",
        "File dialog unavailable. Drop a local image here." => {
            "无法打开选择器，请将图片或文件夹拖到这里"
        }
        "File changed while opening. Reload to try again." => "打开时文件发生变化，请重新载入",
        "File exceeds 256 MiB" => "文件超过 256 MiB 限制",
        "Image dimensions exceed safe limits" | "Animation dimensions exceed safe limits" => {
            "图片尺寸超出安全范围"
        }
        "Animation exceeds the frame budget" => "动画超过帧数或内存上限",
        "JPEG buffer exceeds safe limits" => "JPEG 解码所需内存超过安全上限",
        "SVG exceeds 4 MiB" => "SVG 文件超过 4 MiB 限制",
        "SVG dimensions exceed safe limits" => "SVG 尺寸超出安全范围",
        "SVG nesting exceeds safe limits"
        | "SVG expansion exceeds safe limits"
        | "SVG layers exceed safe limits" => "SVG 图层或嵌套结构过于复杂",
        _ => "图片数据不完整、损坏或超出支持范围",
    }
}

fn paint_grid(
    bounds: Bounds<gpui::Pixels>,
    target: Bounds<gpui::Pixels>,
    ui: Ui,
    window: &mut Window,
) {
    let area = bounds.intersect(&target);
    let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
    if w <= 0. || h <= 0. {
        return;
    }
    let (light, dark) = if ui.dark {
        (0x303137, 0x25262b)
    } else {
        (0xffffff, 0xe1e2e8)
    };
    window.paint_quad(fill(area, rgb(light)));
    let step = (w.max(h) / 160.).max(14.);
    for y in 0..(h / step).ceil() as usize {
        for x in (y % 2..(w / step).ceil() as usize).step_by(2) {
            let (dx, dy) = (step * x as f32, step * y as f32);
            let origin = area.origin + point(px(dx), px(dy));
            let extent = size(px((w - dx).min(step)), px((h - dy).min(step)));
            window.paint_quad(fill(Bounds::new(origin, extent), rgb(dark)));
        }
    }
}

fn paint_photo(
    display: &super::Displayed,
    view: lumaview::geometry::View,
    space: lumaview::geometry::Space,
    left: f32,
    checker: bool,
    ui: Ui,
    window: &mut Window,
) -> bool {
    let bounds = Bounds::new(
        point(px(left), px(0.)),
        size(px(space.viewport[0]), px(space.viewport[1])),
    );
    let placement = view.place(space);
    let [x, y] = placement.origin;
    let [w, h] = placement.extent;
    let target = Bounds::new(point(px(x + left), px(y)), size(px(w), px(h)));
    if checker {
        paint_grid(bounds, target, ui, window);
    }
    // Painting transparent detail over an existing preview would apply
    // alpha twice. Use either the complete visible crop or the preview.
    if let Some(detail) = display.visible_detail(placement, space) {
        let (dx, dy) = (w / space.image[0] as f32, h / space.image[1] as f32);
        let r = detail.region;
        let pos = point(px(left + x + r.x as f32 * dx), px(y + r.y as f32 * dy));
        let extent = size(px(r.width as f32 * dx), px(r.height as f32 * dy));
        if window
            .paint_image(
                bounds,
                Bounds::new(pos, extent),
                Default::default(),
                detail.pixels.clone(),
                0,
                false,
            )
            .is_ok()
        {
            return true;
        }
    }
    if let Err(error) = window.paint_image(
        bounds,
        target,
        Default::default(),
        display.pixels.clone(),
        display.frame,
        false,
    ) {
        eprintln!("Image rendering failed: {error}");
        return false;
    }
    true
}
