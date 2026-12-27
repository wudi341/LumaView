//! A separate native window, shared by all viewers.
use crate::{
    keys,
    preferences::Preferences,
    ui::{Icon, Ui},
};
use gpui::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, KeyDownEvent, TitlebarOptions, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use lumaview::{
    command::Command,
    config::{Language, Settings, StartSize, Theme},
};

pub fn open(cx: &mut App) {
    if let Some(handle) = cx
        .windows()
        .into_iter()
        .find_map(|w| w.downcast::<SettingsWindow>())
    {
        let _ = handle.update(cx, |_, window, _| window.activate_window());
        return;
    }
    let height = cx
        .primary_display()
        .map_or(640., |d| f32::from(d.bounds().size.height) - 72.)
        .clamp(360., 650.);
    let title = Command::Preferences.label(Preferences::get(cx).language.chinese());
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(540.), px(height)),
            cx,
        ))),
        window_min_size: Some(size(px(456.), px(340.))),
        app_id: Some(crate::IDENTIFIER.into()),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        cx.new(|cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            let mut previous = Preferences::snapshot(cx);
            let mut failed = Preferences::failed(cx);
            cx.observe_global_in::<Preferences>(window, move |_, window, cx| {
                let old = std::mem::replace(&mut previous, Preferences::snapshot(cx));
                let was_failed = std::mem::replace(&mut failed, Preferences::failed(cx));
                if old.language != previous.language {
                    window
                        .set_window_title(Command::Preferences.label(previous.language.chinese()));
                }
                if was_failed != failed || Preferences::redraw_settings(&old, &previous) {
                    cx.notify();
                }
            })
            .detach();
            cx.observe_window_activation(window, |_, window, cx| {
                if window.is_window_active() {
                    Preferences::refresh_history(cx);
                }
                cx.notify();
            })
            .detach();
            cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                .detach();
            SettingsWindow {
                focus,
                keyboard: false,
                scroll: Default::default(),
                capture: None,
                conflict: None,
            }
        })
    })
    .detach_and_log_err(cx);
}

struct SettingsWindow {
    focus: FocusHandle,
    keyboard: bool,
    scroll: gpui::ScrollHandle,
    capture: Option<Command>,
    conflict: Option<Conflict>,
}

#[derive(Clone, Copy)]
enum Conflict {
    Used(Command),
    Reserved,
}

// Tabs and Reset come first. Content tab indices encode the direct child
// of the scrolling list. Choices within one row use insertion order.
const CONTENT: isize = 2;

fn section(ui: Ui, label: &'static str) -> Div {
    div()
        .mt(px(15.))
        .mb(px(3.))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(ui.muted))
        .child(label)
}

fn choices<T: Copy + Eq + 'static>(
    ui: Ui,
    id: &'static str,
    row: isize,
    label: &'static str,
    value: T,
    choices: &[(T, &'static str)],
    set: fn(&mut Settings, T),
) -> Div {
    let mut bar = div()
        .id(id)
        .role(gpui::Role::RadioGroup)
        .aria_label(label)
        .flex()
        .gap(px(2.))
        .bg(rgb(ui.bg))
        .rounded(px(9.))
        .p(px(3.));
    for (i, &(choice, name)) in choices.iter().enumerate() {
        bar = bar.child(
            div()
                .id((id, i))
                .role(gpui::Role::RadioButton)
                .aria_label(format!("{label} · {name}"))
                .aria_toggled((choice == value).into())
                .tab_index(CONTENT + row)
                .focus_visible(ui.focus_ring())
                .cursor_pointer()
                .py(px(4.))
                .px(px(10.))
                .rounded(px(7.))
                .text_size(px(13.))
                .text_color(rgb(ui.muted))
                .when(choice == value, |s| {
                    s.bg(rgb(ui.panel))
                        .text_color(rgb(ui.ink))
                        .shadow_sm()
                        .font_weight(FontWeight::MEDIUM)
                })
                .when(choice != value, |s| {
                    s.hover(move |s| s.bg(rgb(ui.hover)).text_color(rgb(ui.ink)))
                })
                .child(name)
                .on_click(move |_, _, cx| Preferences::edit(cx, |p| set(p, choice))),
        );
    }
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(44.))
        .flex_none()
        .child(label)
        .child(bar)
}

fn toggle(
    ui: Ui,
    id: &'static str,
    row: isize,
    label: &'static str,
    value: bool,
    set: fn(&mut Settings, bool),
) -> impl IntoElement {
    div()
        .id(id)
        .role(gpui::Role::Switch)
        .aria_label(label)
        .aria_toggled(value.into())
        .tab_index(CONTENT + row)
        .focus_visible(ui.focus_ring())
        .rounded(px(7.))
        .mx(px(-6.))
        .px(px(6.))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_between()
        .h(px(38.))
        .flex_none()
        .child(label)
        .child(
            div()
                .w(px(34.))
                .h(px(20.))
                .p(px(3.))
                .rounded_full()
                .bg(rgb(if value { ui.accent } else { ui.edge }))
                .flex()
                .items_center()
                .when(value, |s| s.justify_end())
                .child(
                    div()
                        .size(px(14.))
                        .rounded_full()
                        .shadow_sm()
                        .bg(rgb(if value { ui.contrast } else { ui.panel })),
                ),
        )
        .on_click(move |_, _, cx| Preferences::edit(cx, |p| set(p, !value)))
}

impl SettingsWindow {
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = keys::key(&event.keystroke);
        if let Some(cmd) = self.capture {
            // An assignment of Space or Enter must not click the same row again.
            window.prevent_default();
            cx.stop_propagation();
            if key == "escape" {
                self.capture = None;
                self.conflict = None;
            } else if lumaview::command::reserved(&key, cfg!(target_os = "macos")) {
                self.conflict = Some(Conflict::Reserved);
            } else if !event.keystroke.is_modifier_key() && !event.keystroke.key.is_empty() {
                Preferences::edit(cx, |p| {
                    self.conflict = cmd.bind(&key, &mut p.shortcuts).err().map(Conflict::Used);
                    if self.conflict.is_none() {
                        self.capture = None;
                    }
                });
            }
            cx.notify();
        } else if matches!(key.as_str(), "tab" | "shift-tab") {
            if key == "tab" {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
            if let Some(handle) = window.focused(cx)
                && handle.tab_index >= CONTENT
            {
                self.scroll
                    .scroll_to_item((handle.tab_index - CONTENT) as usize);
            }
            cx.notify();
        } else {
            match Command::resolve(&key, &Preferences::get(cx).shortcuts) {
                Some(Command::Close | Command::Escape) => window.remove_window(),
                Some(Command::Quit) => cx.quit(),
                Some(Command::NewWindow) => crate::open_window(None, cx),
                _ => return,
            }
            window.prevent_default();
            cx.stop_propagation();
        }
    }

    fn general(&self, ui: Ui, p: &Settings) -> impl IntoElement {
        let system = ui.t("System", "跟随系统");
        div()
            .id("general")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(24.))
            .pb(px(20.))
            .child(section(ui, ui.t("Appearance", "外观")))
            .child(choices(
                ui,
                "theme",
                1,
                ui.t("Theme", "主题"),
                p.theme,
                &[
                    (Theme::System, system),
                    (Theme::Light, ui.t("Light", "浅色")),
                    (Theme::Dark, ui.t("Dark", "深色")),
                ],
                |p, v| p.theme = v,
            ))
            .child(choices(
                ui,
                "language",
                2,
                ui.t("Language", "语言"),
                p.language,
                &[
                    (Language::System, system),
                    (Language::English, "English"),
                    (Language::Chinese, "简体中文"),
                ],
                |p, v| p.language = v,
            ))
            .child(toggle(
                ui,
                "checker",
                3,
                ui.t("Transparency grid", "透明区域显示棋盘格"),
                p.checker,
                |p, v| p.checker = v,
            ))
            .child(section(ui, ui.t("Viewing", "浏览")))
            .child(choices(
                ui,
                "zoom",
                5,
                ui.t("Opening size", "初始缩放"),
                p.start_size,
                &[
                    (StartSize::Auto, ui.t("Auto", "自动")),
                    (StartSize::Fit, ui.t("Fit", "适应窗口")),
                    (StartSize::Original, "100%"),
                ],
                |p, v| p.start_size = v,
            ))
            .child(choices(
                ui,
                "slide",
                6,
                ui.t("Slide duration", "幻灯片间隔"),
                p.slideshow_secs,
                &[(2, "2 s"), (3, "3 s"), (5, "5 s"), (10, "10 s")],
                |p, v| p.slideshow_secs = v,
            ))
            .child(toggle(
                ui,
                "wrap",
                7,
                ui.t("Loop at the ends of a folder", "循环浏览"),
                p.wrap,
                |p, v| p.wrap = v,
            ))
            .child(toggle(
                ui,
                "restore",
                8,
                ui.t("Remember window position and size", "记住窗口位置和大小"),
                p.restore_window,
                |p, v| {
                    p.restore_window = v;
                    if !v {
                        p.window = None;
                    }
                },
            ))
            .child(section(ui, ui.t("Performance and privacy", "性能与隐私")))
            .child(choices(
                ui,
                "memory",
                10,
                ui.t("Cache (MiB)", "缓存 (MiB)"),
                p.cache_mib,
                &[
                    (64, "64"),
                    (128, "128"),
                    (192, "192"),
                    (256, "256"),
                    (512, "512"),
                ],
                |p, v| p.cache_mib = v,
            ))
            .child(toggle(
                ui,
                "prefetch",
                11,
                ui.t("Preload adjacent images", "预载相邻图片"),
                p.prefetch,
                |p, v| p.prefetch = v,
            ))
            .child(toggle(
                ui,
                "history",
                12,
                ui.t("Remember recent images", "保留最近打开的图片"),
                p.history,
                |p, v| p.history = v,
            ))
            .when(!p.recent.is_empty(), |rows| {
                rows.child(
                    div()
                        .id("clear-history")
                        .role(gpui::Role::Button)
                        .aria_label(ui.t("Clear recent images", "清空最近记录"))
                        .tab_index(CONTENT + 13)
                        .focus_visible(ui.focus_ring())
                        .rounded(px(7.))
                        .px(px(6.))
                        .flex()
                        .items_center()
                        .h(px(30.))
                        .cursor_pointer()
                        .text_color(rgb(ui.accent))
                        .hover(|s| s.underline())
                        .child(ui.t("Clear recent images", "清空最近记录"))
                        .on_click(|_, window, cx| {
                            window.focus_prev(cx);
                            Preferences::edit(cx, |p| p.recent.clear());
                        }),
                )
            })
    }

    fn shortcuts(&self, ui: Ui, p: &Settings, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div()
            .id("shortcut-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(24.))
            .pb(px(18.));
        for (row, &cmd) in Command::ALL
            .iter()
            .filter(|&&cmd| cmd != Command::Escape)
            .enumerate()
        {
            let active = self.capture == Some(cmd);
            let key = if active {
                ui.t("Press keys…", "按下快捷键…").to_string()
            } else {
                keys::display(cmd, &p.shortcuts)
            };
            list = list.child(
                div()
                    .id(cmd.id())
                    .role(gpui::Role::Button)
                    .aria_label(format!("{} · {key}", cmd.label(ui.zh)))
                    .tab_index(CONTENT + row as isize)
                    .focus_visible(ui.focus_ring())
                    .rounded(px(7.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(40.))
                    .cursor_pointer()
                    .hover(move |s| s.text_color(rgb(ui.accent)))
                    .child(cmd.label(ui.zh))
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(3.))
                            .rounded(px(6.))
                            .text_size(px(13.))
                            .border_1()
                            .border_color(rgb(if active { ui.accent } else { ui.edge }))
                            .bg(rgb(if active { ui.selection } else { ui.bg }))
                            .child(key),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.capture = (!active).then_some(cmd);
                        this.conflict = None;
                        cx.notify();
                    })),
            );
        }
        let message = match self.conflict {
            Some(Conflict::Used(cmd)) => format!(
                "{}{}",
                ui.t("Already used by ", "快捷键已用于"),
                cmd.label(ui.zh)
            ),
            Some(Conflict::Reserved) => ui
                .t(
                    "Reserved for system or keyboard navigation.",
                    "此按键用于系统操作或键盘导航。",
                )
                .to_string(),
            None => ui
                .t(
                    "Click a row, then press a shortcut. Esc cancels.",
                    "点击一行后按下快捷键。Esc 取消。",
                )
                .to_string(),
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .px(px(24.))
                    .py(px(14.))
                    .flex()
                    .justify_between()
                    .text_xs()
                    .text_color(rgb(if self.conflict.is_some() {
                        ui.error
                    } else {
                        ui.muted
                    }))
                    .child(message)
                    .child(
                        div()
                            .id("reset-shortcuts")
                            .role(gpui::Role::Button)
                            .aria_label(ui.t("Reset all", "全部重置"))
                            .tab_index(1)
                            .focus_visible(ui.focus_ring())
                            .rounded(px(4.))
                            .px_2()
                            .cursor_pointer()
                            .text_color(rgb(ui.accent))
                            .hover(|s| s.underline())
                            .child(ui.t("Reset all", "全部重置"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.capture = None;
                                this.conflict = None;
                                Preferences::edit(cx, |p| p.shortcuts.clear());
                                cx.notify();
                            })),
                    ),
            )
            .child(list)
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Ui::get(window, cx);
        crate::native_menu::update(
            crate::native_menu::State {
                settings: true,
                capture: self.capture.is_some(),
                ..Default::default()
            },
            window,
            cx,
        );
        let mut tabs = div()
            .flex()
            .gap_2()
            .p(px(12.))
            .justify_center()
            .border_b_1()
            .border_color(rgb(ui.edge));
        for (keyboard, label, icon) in [
            (false, ui.t("General", "通用"), Icon::Settings),
            (true, ui.t("Shortcuts", "快捷键"), Icon::Key),
        ] {
            let active = self.keyboard == keyboard;
            let color = if active { ui.accent } else { ui.muted };
            tabs = tabs.child(
                div()
                    .id(("settings-tab", keyboard as usize))
                    .role(gpui::Role::Tab)
                    .aria_label(label)
                    .aria_selected(active)
                    .tab_index(0)
                    .focus_visible(ui.focus_ring())
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py(px(7.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .text_color(rgb(color))
                    .when(active, |s| s.bg(rgb(ui.selection)))
                    .when(!active, |s| s.hover(move |s| s.bg(rgb(ui.hover))))
                    .child(icon.draw(color, 17.))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.keyboard != keyboard {
                            this.scroll = Default::default();
                        }
                        this.keyboard = keyboard;
                        this.capture = None;
                        this.conflict = None;
                        cx.notify();
                    })),
            );
        }
        let prefs = Preferences::get(cx).clone();
        let body = if self.keyboard {
            self.shortcuts(ui, &prefs, cx).into_any_element()
        } else {
            self.general(ui, &prefs).into_any_element()
        };
        div()
            .id("settings")
            .role(gpui::Role::Group)
            .aria_label(Command::Preferences.label(ui.zh))
            .tab_group()
            .track_focus(&self.focus)
            .on_action(
                |action: &crate::native_menu::Invoke, window, cx| match action.command {
                    Command::Close => window.remove_window(),
                    Command::Quit => cx.quit(),
                    Command::NewWindow => crate::open_window(None, cx),
                    _ => {}
                },
            )
            .on_action(|_: &crate::native_menu::Minimize, window, _| window.minimize_window())
            .capture_key_down(cx.listener(Self::key))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(ui.panel))
            .text_color(rgb(ui.ink))
            .text_sm()
            .child(tabs)
            .child(body)
            .when(Preferences::failed(cx), |s| {
                s.child(div().p_2().text_color(rgb(ui.error)).text_xs().child(ui.t(
                    "Settings file unavailable. Changes apply only in this session.",
                    "无法读写设置文件。本次更改仅在当前会话生效。",
                )))
            })
    }
}
