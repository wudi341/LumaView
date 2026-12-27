use super::Viewer;
use crate::{
    keys,
    preferences::Preferences as Prefs,
    ui::{Icon, Ui},
};
use gpui::{Context, Div, MouseButton, Window, div, prelude::*, px, rgb};
use lumaview::command::Command;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Main,
    View,
    Transform,
    Recent,
}

#[derive(Clone, Copy)]
pub(super) struct Popup {
    page: Page,
    origin: [f32; 2],
    selected: Option<usize>,
    deferred_open: Option<usize>,
}

impl Popup {
    // A focus refresh can overlap keyboard navigation in a newly created
    // window. Never apply an old row number to a changed list.
    fn ready_open(&mut self, changed: bool, available: bool) -> Option<usize> {
        if self.page != Page::Recent {
            return None;
        }
        if changed {
            self.selected = None;
            self.deferred_open = None;
        }
        if available {
            self.deferred_open.take()
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
enum Item {
    Run(Command, Icon),
    Page(Page, Icon),
    History(usize),
    Clear,
}

impl Page {
    fn label(self, ui: Ui) -> &'static str {
        match self {
            Self::Main => ui.t("Back", "返回"),
            Self::View => ui.t("View", "显示"),
            Self::Transform => ui.t("Rotate and flip", "旋转和翻转"),
            Self::Recent => Command::Recent.label(ui.zh),
        }
    }
}

impl Viewer {
    pub(super) fn show_menu(&mut self, page: Page, origin: [f32; 2], cx: &mut Context<Self>) {
        self.drag = None;
        self.over_controls = false;
        self.menu_scroll = Default::default();
        self.popup = Some(Popup {
            page,
            origin,
            selected: None,
            deferred_open: None,
        });
        cx.notify();
    }

    fn items(&self, page: Page, cx: &Context<Self>) -> Vec<Item> {
        use Command::*;
        use Item::Run;
        let prefs = Prefs::get(cx);
        let mut entries = Vec::new();
        if page != Page::Main {
            entries.push(Item::Page(Page::Main, Icon::Back));
        }
        match page {
            Page::Main => {
                entries.extend([Run(Open, Icon::Image), Run(Folder, Icon::Folder)]);
                if !prefs.recent.is_empty() && !Prefs::failed(cx) {
                    entries.push(Item::Page(Page::Recent, Icon::Clock));
                }
                entries.push(Run(NewWindow, Icon::Window));
                if let Some(display) = &self.display {
                    entries.push(Item::Page(Page::View, Icon::Fit));
                    entries.push(Item::Page(Page::Transform, Icon::RotateR));
                    entries.push(Run(Compare, Icon::Compare));
                    if self.catalog.len() > 1 {
                        entries.push(Run(Strip, Icon::Strip));
                    }
                    if display.pixels.frame_count() > 1 {
                        entries.push(Run(
                            Play,
                            if self.jobs.animation.is_some() {
                                Icon::Pause
                            } else {
                                Icon::Play
                            },
                        ));
                    }
                    if self.catalog.len() > 1 {
                        entries.push(Run(Slide, Icon::Slide));
                    }
                    entries.extend([
                        Run(Info, Icon::Info),
                        Run(CopyImage, Icon::Copy),
                        Run(CopyPath, Icon::Link),
                        Run(Reveal, Icon::Folder),
                    ]);
                }
                if self.path.is_some() {
                    entries.push(Run(Reload, Icon::Reload));
                }
                entries.extend([
                    Run(Fullscreen, Icon::Full),
                    Run(Preferences, Icon::Settings),
                ]);
            }
            Page::View => {
                entries.extend([
                    Run(Enlarge, Icon::Plus),
                    Run(Reduce, Icon::Minus),
                    Run(Fit, Icon::Fit),
                    Run(Original, Icon::Actual),
                    Run(Checker, Icon::Grid),
                ]);
                if self
                    .display
                    .as_ref()
                    .is_some_and(|d| d.pixels.frame_count() > 1)
                {
                    entries.extend([Run(PreviousFrame, Icon::Back), Run(NextFrame, Icon::Step)]);
                }
            }
            Page::Transform => entries.extend([
                Run(Left, Icon::RotateL),
                Run(Right, Icon::RotateR),
                Run(Mirror, Icon::Mirror),
                Run(Flip, Icon::Flip),
            ]),
            Page::Recent => {
                entries.extend((0..prefs.recent.len()).map(Item::History));
                if !prefs.recent.is_empty() {
                    entries.push(Item::Clear);
                }
            }
        }
        entries
    }

    pub(super) fn refresh_recent_menu(
        &mut self,
        changed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(menu) = &mut self.popup
            && let Some(index) = menu.ready_open(
                changed || Prefs::failed(cx),
                !Prefs::history_unavailable(cx),
            )
        {
            self.activate_item(Item::History(index), window, cx);
        }
    }

    fn activate_item(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        if Prefs::history_unavailable(cx) {
            match item {
                Item::History(index) => {
                    if !Prefs::failed(cx)
                        && let Some(menu) = &mut self.popup
                    {
                        menu.deferred_open = Some(index);
                    }
                    return;
                }
                // Never queue a destructive action on undisplayed rows.
                Item::Clear => return,
                _ => {}
            }
        }
        let Some(menu) = self.popup.take() else {
            return;
        };
        match item {
            Item::Run(cmd, _) => self.run(cmd, window, cx),
            Item::Page(page, _) => self.show_menu(page, menu.origin, cx),
            Item::History(index) => {
                if let Some(path) = Prefs::get(cx).recent.get(index).cloned() {
                    self.open(path, window, cx);
                }
            }
            Item::Clear => Prefs::edit(cx, |p| p.recent.clear()),
        }
        if self.popup.is_none() && self.display.is_some() {
            self.wake(window, cx);
        }
        cx.notify();
    }

    pub(super) fn menu_key(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut menu) = self.popup else {
            return false;
        };
        let items = self.items(menu.page, cx);
        match key {
            "escape" => {
                self.popup = None;
                self.wake(window, cx);
            }
            "left" if menu.page != Page::Main => self.show_menu(Page::Main, menu.origin, cx),
            "left" => {}
            "home" | "end" | "up" | "down" | "tab" | "shift-tab" => {
                let n = items.len();
                let index = match key {
                    "home" => 0,
                    "end" => n - 1,
                    "down" | "tab" => menu.selected.map_or(0, |i| (i + 1) % n),
                    _ => menu.selected.map_or(n - 1, |i| (i + n - 1) % n),
                };
                self.menu_scroll.scroll_to_item(index);
                menu.selected = Some(index);
                menu.deferred_open = None;
                self.popup = Some(menu);
            }
            "enter" | "space" | "right" => {
                if let Some(&item) = menu.selected.and_then(|i| items.get(i))
                    && (key != "right" || matches!(item, Item::Page(..)))
                {
                    self.activate_item(item, window, cx);
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }

    pub(super) fn menu(&self, menu: Popup, ui: Ui, window: &Window, cx: &mut Context<Self>) -> Div {
        let mut entries = self.items(menu.page, cx);
        if menu.page == Page::Recent && Prefs::history_unavailable(cx) {
            // Keep the logical rows for key handling, but render only Back.
            entries.truncate(1);
        }
        let width = if menu.page == Page::Recent {
            318.
        } else {
            282.
        };
        let size = window.viewport_size();
        // Keep keyboard-scrolled rows fully visible, even at minimum height.
        let rows = ((f32::from(size.height) - 30.) / 32.).floor().max(1.);
        let height = (entries.len() as f32).min(rows) * 32. + 14.;
        let left = menu.origin[0]
            .min(f32::from(size.width) - width - 8.)
            .max(8.);
        let top = menu.origin[1]
            .min(f32::from(size.height) - height - 8.)
            .max(8.);
        let shell = ui
            .surface()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(height))
            .p(px(6.))
            .occlude();
        let mut panel = div()
            .id(("menu", menu.page as usize))
            .role(gpui::Role::Menu)
            .track_scroll(&self.menu_scroll)
            .size_full()
            .overflow_y_scroll();
        let prefs = Prefs::get(cx).clone();
        for (index, item) in entries.into_iter().enumerate() {
            let (label, icon, key, selected) = match item {
                Item::Run(cmd, icon) => {
                    let selected = match cmd {
                        Command::Info => self.info,
                        Command::Slide => self.slideshow,
                        Command::Compare => self.reference.is_some(),
                        Command::Strip => self.strip,
                        Command::Checker => prefs.checker,
                        Command::Fullscreen => window.is_fullscreen(),
                        _ => false,
                    };
                    (
                        cmd.label(ui.zh).to_string(),
                        icon,
                        keys::display(cmd, &prefs.shortcuts),
                        selected,
                    )
                }
                Item::Page(page, icon) => (page.label(ui).to_owned(), icon, String::new(), false),
                Item::History(i) => {
                    let path = &prefs.recent[i];
                    (
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        Icon::Image,
                        String::new(),
                        false,
                    )
                }
                Item::Clear => (
                    ui.t("Clear history", "清空记录").to_owned(),
                    Icon::Close,
                    String::new(),
                    false,
                ),
            };
            let color = if selected { ui.accent } else { ui.muted };
            panel =
                panel.child(
                    div()
                        .id(("item", index))
                        .role(gpui::Role::MenuItem)
                        .aria_label(label.clone())
                        .when(!key.is_empty(), |s| s.aria_keyshortcuts(key.clone()))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .h(px(32.))
                        .px(px(8.))
                        .text_size(px(13.))
                        .when(menu.selected == Some(index), |s| {
                            s.aria_active_descendant().bg(rgb(ui.selection))
                        })
                        .hover(move |s| s.bg(rgb(ui.hover)))
                        .child(if selected { Icon::Check } else { icon }.draw(color, 16.))
                        .child(div().flex_1().min_w_0().truncate().child(label))
                        .when(!key.is_empty(), |s| {
                            s.child(div().text_xs().text_color(rgb(ui.muted)).child(key))
                        })
                        .when(matches!(item,Item::Page(page,_) if page!=Page::Main), |s| {
                            s.child(Icon::Next.draw(ui.muted, 14.))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.activate_item(item, window, cx)
                        })),
                );
        }
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.popup = None;
                    this.wake(window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    this.show_menu(Page::Main, super::input::coords(event.position), cx);
                    cx.stop_propagation();
                }),
            )
            .child(shell.child(panel))
    }
}

#[cfg(test)]
mod tests {
    use super::{Page, Popup};

    #[test]
    fn pending_open_requires_an_unchanged_list_and_is_consumed_once() {
        let pending = Popup {
            page: Page::Recent,
            origin: [0., 0.],
            selected: Some(2),
            deferred_open: Some(1),
        };
        let mut same = pending;
        assert_eq!(same.ready_open(false, false), None);
        assert_eq!(same.ready_open(false, true), Some(1));
        assert_eq!(same.ready_open(false, true), None);
        for available in [false, true] {
            let mut changed = pending;
            assert_eq!(changed.ready_open(true, available), None);
            assert_eq!(changed.selected, None);
            assert_eq!(changed.ready_open(false, true), None);
        }
    }
}
