use super::Viewer;
use gpui::{
    Context, KeyDownEvent, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollDelta, ScrollEvent,
    ScrollSource, Window,
};
use lumaview::{catalog::Step, geometry::Zoom};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Open,
    Folder,
    Previous,
    Next,
    First,
    Last,
    Fit,
    Original,
    Enlarge,
    Reduce,
    Right,
    Left,
    Mirror,
    Flip,
    Info,
    Fullscreen,
    Play,
    NextFrame,
    PreviousFrame,
    Reload,
    Close,
    Quit,
    Escape,
}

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
        use Command::*;
        let stroke = &event.keystroke;
        let mods = stroke.modifiers;
        let primary = if cfg!(target_os = "macos") {
            mods.platform
        } else {
            mods.control
        };
        let cmd = match (primary, stroke.key.as_str()) {
            (true, "o") if mods.shift => Folder,
            (true, "o") => Open,
            (true, "w") => Close,
            (true, "q") => Quit,
            (true, "f") => Flip,
            (_, "f11") => Fullscreen,
            (_, "enter") if mods.alt => Fullscreen,
            (_, "escape") => Escape,
            (_, "+" | "=") => Enlarge,
            (_, "-") => Reduce,
            (_, "0") => Fit,
            (false, "1" | "o") => Original,
            (false, "left" | "pageup") => Previous,
            (false, "right" | "pagedown" | "space") => Next,
            (false, "home") => First,
            (false, "end") => Last,
            (false, "up") => Right,
            (false, "down") => Left,
            (false, "f") => Mirror,
            (false, "i") => Info,
            (false, "p") => Play,
            (false, "n") => NextFrame,
            (false, "b") => PreviousFrame,
            (_, "f5") | (true, "r") => Reload,
            _ => return,
        };
        self.run(cmd, window, cx);
    }

    pub(super) fn run(&mut self, cmd: Command, window: &mut Window, cx: &mut Context<Self>) {
        use Command::*;
        match cmd {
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
            Info => self.info = !self.info,
            Fullscreen => window.toggle_fullscreen(),
            Play => {
                if self.jobs.animation.take().is_none() {
                    self.play(window, cx);
                }
            }
            NextFrame | PreviousFrame => {
                self.jobs.animation = None;
                self.advance_frame(cmd == NextFrame, cx);
            }
            Close => window.remove_window(),
            Quit => cx.quit(),
            Escape if self.info => self.info = false,
            Escape if window.is_fullscreen() => window.toggle_fullscreen(),
            Escape => self.view.reset(Zoom::Auto),
        }
        if matches!(cmd, Original | Fit | Enlarge | Reduce | Escape) {
            self.refine(window, cx);
        }
        cx.notify();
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
            self.view.toggle_original(space, point);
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
            self.view
                .zoom_at(space, coords(event.position), exponent.clamp(-2., 2.).exp());
        }
        self.refine(window, cx);
        cx.notify();
    }
}
