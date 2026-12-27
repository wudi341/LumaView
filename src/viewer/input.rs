use super::Viewer;
use gpui::{
    Context, KeyDownEvent, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollDelta, ScrollEvent,
    ScrollSource, Window,
};
use lumaview::{catalog::Step, geometry::Zoom};

use super::menu::Page;
use crate::{preferences::Preferences as Prefs, ui::Ui};
use lumaview::command::Command;

pub(super) fn coords(point: Point<Pixels>) -> [f32; 2] {
    [point.x.into(), point.y.into()]
}

impl Viewer {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = crate::keys::key(&event.keystroke);
        if self.popup.is_some() && self.menu_key(&key, window, cx) {
            window.prevent_default();
            cx.stop_propagation();
            return;
        }
        if self.display.is_none() {
            match key.as_str() {
                "tab" => return window.focus_next(cx),
                "shift-tab" => return window.focus_prev(cx),
                "space" | "enter" if !self.focus.is_focused(window) => return,
                _ => {}
            }
        }
        if let Some(cmd) = Command::resolve(&key, &Prefs::get(cx).shortcuts) {
            self.run(cmd, window, cx);
        }
    }

    pub(super) fn run(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        use Command::*;
        let dismissed = self.popup.take().is_some();
        match cmd {
            ContextMenu => {
                self.focus.focus(window, cx);
                let area = window.viewport_size();
                self.show_menu(
                    Page::Main,
                    [
                        (f32::from(area.width) - 282.) / 2.,
                        (f32::from(area.height) - 450.).max(16.) / 2.,
                    ],
                    cx,
                );
                self.menu_key("down", window, cx);
            }
            NewWindow => crate::open_window(None, cx),
            Preferences => crate::settings::open(cx),
            Recent if Prefs::failed(cx) => {
                let ui = Ui::get(window, cx);
                self.message(
                    ui.t("Cannot read recent images", "无法读取最近记录"),
                    window,
                    cx,
                );
            }
            Recent if Prefs::get(cx).recent.is_empty() => {
                let ui = Ui::get(window, cx);
                self.message(ui.t("No recent images", "暂无最近打开的图片"), window, cx);
            }
            Recent => self.show_menu(Page::Recent, [24., 36.], cx),
            Checker => Prefs::edit(cx, |p| p.checker = !p.checker),
            Compare => self.toggle_compare(window, cx),
            Strip => {
                self.strip = !self.strip;
                self.refresh_thumbnails(window, cx);
                self.refine(window, cx);
            }
            Slide => {
                let ui = Ui::get(window, cx);
                if self.catalog.len() > 1 {
                    self.slideshow = !self.slideshow;
                    self.schedule_slide(window, cx);
                    self.message(
                        if self.slideshow {
                            ui.t("Slideshow started", "幻灯片已开始")
                        } else {
                            ui.t("Slideshow stopped", "幻灯片已停止")
                        },
                        window,
                        cx,
                    );
                } else {
                    self.message(
                        ui.t(
                            "Open a folder with at least two images",
                            "文件夹中至少需要两张图片",
                        ),
                        window,
                        cx,
                    );
                }
            }
            CopyImage => self.copy_image(window, cx),
            CopyPath => self.copy_path(window, cx),
            Reveal => {
                if let Some(path) = &self.path {
                    cx.reveal_path(path);
                }
            }
            Open | Folder => self.pick(cmd == Folder, window, cx),
            Previous => self.step(Step::Previous, window, cx),
            Next => self.step(Step::Next, window, cx),
            First => self.step(Step::First, window, cx),
            Last => self.step(Step::Last, window, cx),
            Reload => {
                if let Some(path) = &self.path {
                    super::loader::invalidate(path);
                    self.open(path.clone(), window, cx);
                }
            }
            Right | Left => self.transform(self.transform.turn(cmd == Right), window, cx),
            Mirror => self.transform(self.transform.horizontal(), window, cx),
            Flip => self.transform(self.transform.vertical(), window, cx),
            Original => self.view.reset(Zoom::Scale(1.)),
            Fit => self.view.reset(Zoom::Fit),
            Enlarge | Reduce => {
                if let Some(space) = self.space(window) {
                    self.view.zoom_at(
                        space,
                        space.center(),
                        if cmd == Enlarge { 1.25 } else { 0.8 },
                    );
                }
            }
            Info => {
                self.info = !self.info;
                self.read_metadata(cx);
            }
            Fullscreen => window.toggle_fullscreen(),
            Play => {
                if self.jobs.animation.take().is_none()
                    && !std::mem::take(&mut self.resume_animation)
                {
                    self.play(window, cx);
                }
            }
            NextFrame | PreviousFrame => {
                self.jobs.animation = None;
                self.resume_animation = false;
                self.advance_frame(cmd == NextFrame, cx);
            }
            Close => {
                Prefs::remember_bounds(window, cx);
                window.remove_window();
            }
            Quit => {
                Prefs::remember_bounds(window, cx);
                cx.quit();
            }
            Escape if self.slideshow => {
                self.slideshow = false;
                self.jobs.slide = None;
            }
            Escape if self.info => self.info = false,
            Escape if self.reference.is_some() => self.toggle_compare(window, cx),
            Escape if self.strip => {
                self.strip = false;
                self.clear_thumbnails(window, cx);
            }
            Escape if window.is_fullscreen() => window.toggle_fullscreen(),
            Escape => self.view.reset(Zoom::Auto),
        }
        if matches!(cmd, Original | Fit | Enlarge | Reduce | Escape) {
            self.refine(window, cx);
        }
        if dismissed || !matches!(cmd, Previous | Next | First | Last) {
            cx.notify();
        }
    }

    pub(super) fn start_drag(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(space) = self.space(window) else {
            return;
        };
        let point = coords(event.position);
        if event.click_count == 2 {
            self.drag = None;
            self.view
                .toggle_original(space, self.pane_point(window, point));
            self.refine(window, cx);
        } else {
            self.drag = Some(point);
        }
        cx.notify();
    }

    pub(super) fn moved(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.display.is_some() && self.popup.is_none() {
            self.wake(window, cx);
            if self.info {
                cx.notify();
            }
        }
        if !event.dragging() {
            if self.drag.take().is_some() {
                cx.notify();
            }
            return;
        }
        if let (Some(prev), Some(space)) = (self.drag, self.space(window)) {
            let point = coords(event.position);
            self.drag = Some(point);
            self.view
                .pan(space, [point[0] - prev[0], point[1] - prev[1]]);
            self.refine(window, cx);
            cx.notify();
        }
    }

    pub(super) fn scroll(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(space) = self.space(window) else {
            return;
        };
        if let (ScrollSource::Touch, ScrollDelta::Pixels(delta)) = (event.source, event.delta) {
            self.view.pan(space, coords(delta));
        } else {
            let exponent = match event.delta {
                ScrollDelta::Lines(lines) => lines.y.clamp(-1., 1.) * 0.18,
                ScrollDelta::Pixels(delta) => f32::from(delta.y) * 0.004,
            };
            self.view.zoom_at(
                space,
                self.pane_point(window, coords(event.position)),
                exponent.clamp(-2., 2.).exp(),
            );
        }
        self.refine(window, cx);
        cx.notify();
    }
}
