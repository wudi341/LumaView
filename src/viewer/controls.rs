use super::{Displayed, Viewer, input::coords, menu::Page};
use crate::{
    keys,
    preferences::Preferences as Prefs,
    ui::{Icon, Ui},
};
use gpui::{Context, Div, FontWeight, Stateful, Window, div, img, prelude::*, px, rgb};
use lumaview::{command::Command, geometry::Placement};

fn rule(ui: Ui) -> Div {
    div().w(px(1.)).h(px(18.)).mx(px(4.)).bg(rgb(ui.edge))
}

impl Viewer {
    fn button(
        &self,
        cmd: Command,
        icon: Icon,
        active: bool,
        ui: Ui,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let label = format!(
            "{}    {}",
            cmd.label(ui.zh),
            keys::display(cmd, &Prefs::get(cx).shortcuts)
        );
        ui.tool(cmd.id(), icon, label, active)
            .aria_label(cmd.label(ui.zh))
            .aria_keyshortcuts(keys::display(cmd, &Prefs::get(cx).shortcuts))
            .when(self.display.is_none(), |s| {
                s.tab_index(0).focus_visible(ui.focus_ring())
            })
            .on_click(cx.listener(move |this, _, window, cx| this.run(cmd, window, cx)))
    }

    pub(super) fn failed_file(
        &self,
        path: &std::path::Path,
        message: &str,
        ui: Ui,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        use lumaview::catalog::Step;
        let width = (f32::from(window.viewport_size().width) - 40.).min(480.);
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let mut row = ui
            .surface()
            .flex()
            .items_center()
            .p(px(6.))
            .mt(px(20.))
            .gap(px(4.))
            .occlude();
        let wrap = Prefs::get(cx).wrap;
        if self.catalog.target(Step::Previous, wrap).is_some() {
            row = row.child(self.button(Command::Previous, Icon::Back, false, ui, cx));
        }
        row = row
            .child(self.button(Command::Reload, Icon::Reload, false, ui, cx))
            .child(rule(ui))
            .child(
                div()
                    .id("choose-another")
                    .role(gpui::Role::Button)
                    .aria_label(ui.t("Open another", "打开其他图片"))
                    .tab_index(0)
                    .focus_visible(ui.focus_ring())
                    .cursor_pointer()
                    .h(px(32.))
                    .px_2()
                    .rounded(px(7.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_color(rgb(ui.accent))
                    .hover(move |s| s.bg(rgb(ui.hover)))
                    .child(Icon::Image.draw(ui.accent, 17.))
                    .child(ui.t("Open another", "打开其他图片"))
                    .on_click(cx.listener(|this, _, window, cx| this.pick(false, window, cx))),
            );
        if self.catalog.target(Step::Next, wrap).is_some() {
            row = row.child(self.button(Command::Next, Icon::Next, false, ui, cx));
        }
        div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(width))
            .pb(px(self.strip_height()))
            .child(Icon::Image.draw(ui.muted, 38.))
            .child(
                div()
                    .mt_3()
                    .max_w(px(width))
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(filename),
            )
            .child(
                div()
                    .mt_2()
                    .text_sm()
                    .text_color(rgb(ui.muted))
                    .child(message.to_owned()),
            )
            .child(row)
    }

    pub(super) fn welcome(&self, ui: Ui, window: &Window, cx: &mut Context<Self>) -> Div {
        use Command::*;
        let compact = f32::from(window.viewport_size().height) < 440.;
        let mut actions = div().flex().items_center().gap(px(10.));
        for (cmd, icon, primary) in [(Open, Icon::Image, true), (Folder, Icon::Folder, false)] {
            let fg = if primary { ui.contrast } else { ui.ink };
            actions = actions.child(
                div()
                    .id(cmd.id())
                    .role(gpui::Role::Button)
                    .aria_label(cmd.label(ui.zh))
                    .aria_keyshortcuts(keys::display(cmd, &Prefs::get(cx).shortcuts))
                    .tab_index(0)
                    .focus_visible(ui.focus_ring())
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .cursor_pointer()
                    .rounded(px(9.))
                    .h(px(40.))
                    .px(px(16.))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(fg))
                    .border_1()
                    .when(primary, |s| {
                        s.bg(rgb(ui.accent))
                            .focus_visible(move |style| {
                                style.shadow(vec![
                                    gpui::BoxShadow::new(px(0.), px(0.), rgb(ui.accent).into())
                                        .spread_radius(px(4.)),
                                    gpui::BoxShadow::new(px(0.), px(0.), rgb(ui.bg).into())
                                        .spread_radius(px(2.)),
                                ])
                            })
                            .border_color(rgb(ui.accent))
                            .hover(move |s| s.bg(rgb(if ui.dark { 0xc6c2ff } else { 0x6556e0 })))
                    })
                    .when(!primary, |s| {
                        s.bg(rgb(ui.panel))
                            .border_color(rgb(ui.edge))
                            .hover(move |s| s.bg(rgb(ui.hover)))
                    })
                    .active(|s| s.opacity(0.8))
                    .child(icon.draw(fg, 17.))
                    .child(cmd.label(ui.zh))
                    .on_click(cx.listener(move |this, _, window, cx| this.run(cmd, window, cx))),
            );
        }
        let mut body = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(img(self.logo.clone()).size(px(if compact { 62. } else { 94. })))
            .child(
                div()
                    .mt(px(if compact { 6. } else { 13. }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(if compact { 25. } else { 31. }))
                    .child("LumaView"),
            )
            .child(
                div()
                    .mt(px(5.))
                    .text_sm()
                    .text_color(rgb(ui.muted))
                    .child(ui.t("Drop an image or folder here", "将图片或文件夹拖到这里")),
            )
            .child(div().mt(px(if compact { 14. } else { 26. })).child(actions));
        if !Prefs::get(cx).recent.is_empty() && !Prefs::failed(cx) {
            body = body.child(
                div()
                    .id("history")
                    .role(gpui::Role::Button)
                    .aria_label(Recent.label(ui.zh))
                    .tab_index(0)
                    .focus_visible(ui.focus_ring())
                    .mt(px(if compact { 8. } else { 14. }))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px(px(12.))
                    .py(px(5.))
                    .text_size(px(13.))
                    .rounded(px(7.))
                    .text_color(rgb(ui.muted))
                    .hover(move |s| s.bg(rgb(ui.hover)).text_color(rgb(ui.ink)))
                    .child(Icon::Clock.draw(ui.muted, 15.))
                    .child(Recent.label(ui.zh))
                    .child(Icon::Down.draw(ui.muted, 13.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let area = window.viewport_size();
                        this.show_menu(
                            Page::Recent,
                            [
                                (f32::from(area.width) - 318.) / 2.,
                                f32::from(area.height) / 2. + 141.,
                            ],
                            cx,
                        );
                    })),
            );
        }
        body
    }

    pub(super) fn preferences_button(&self, ui: Ui, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .top(px(14.))
            .right(px(14.))
            .occlude()
            .child(self.button(Command::Preferences, Icon::Settings, false, ui, cx))
    }

    pub(super) fn toolbar(
        &self,
        ui: Ui,
        display: &Displayed,
        scale: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        use Command::*;
        let available = f32::from(window.viewport_size().width);
        let animated = display.pixels.frame_count() > 1;
        let mut row = ui
            .surface()
            .id("toolbar")
            .role(gpui::Role::Toolbar)
            .gap(px(if available >= 620. { 2. } else { 0. }))
            .absolute()
            .bottom(px(18. + self.strip_height()))
            .p(px(5.))
            .flex()
            .items_center()
            .occlude()
            .on_hover(cx.listener(|this, hot: &bool, window, cx| {
                this.over_controls = *hot;
                this.wake(window, cx);
            }));
        if self.catalog.len() > 1 {
            for (cmd, step, icon) in [
                (Previous, lumaview::catalog::Step::Previous, Icon::Back),
                (Next, lumaview::catalog::Step::Next, Icon::Next),
            ] {
                if self.catalog.target(step, Prefs::get(cx).wrap).is_some() {
                    row = row.child(self.button(cmd, icon, false, ui, cx));
                }
            }
            row = row.child(rule(ui));
        }
        if animated {
            row = row.child(self.button(
                Play,
                if self.jobs.animation.is_some() {
                    Icon::Pause
                } else {
                    Icon::Play
                },
                false,
                ui,
                cx,
            ));
            if available >= 620. {
                row = row.child(self.button(NextFrame, Icon::Step, false, ui, cx));
            }
            row = row.child(rule(ui));
        }
        let zoom = if scale < 0.1 {
            format!("{:.1}%", scale * 100.)
        } else {
            format!("{:.0}%", scale * 100.)
        };
        row = row
            .child(self.button(Reduce, Icon::Minus, false, ui, cx))
            .child(
                div()
                    .id("zoom-value")
                    .role(gpui::Role::Button)
                    .aria_label(format!("{} · {zoom}", Original.label(ui.zh)))
                    .cursor_pointer()
                    .rounded(px(7.))
                    .h(px(30.))
                    .min_w(px(55.))
                    .px(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .hover(move |s| s.bg(rgb(ui.hover)))
                    .child(zoom)
                    .on_click(cx.listener(|this, _, window, cx| this.run(Original, window, cx))),
            )
            .child(self.button(Enlarge, Icon::Plus, false, ui, cx))
            .child(self.button(Fit, Icon::Fit, false, ui, cx));
        if available >= 620. {
            row = row.child(rule(ui));
            if self.catalog.len() > 1 {
                row = row.child(self.button(Strip, Icon::Strip, self.strip, ui, cx));
            }
            row = row.child(self.button(Compare, Icon::Compare, self.reference.is_some(), ui, cx));
        }
        if available >= 490. {
            row = row
                .child(rule(ui))
                .child(self.button(Right, Icon::RotateR, false, ui, cx));
            if available >= 570. {
                row = row.child(self.button(Checker, Icon::Grid, Prefs::get(cx).checker, ui, cx));
            }
        }
        row = row.child(rule(ui));
        if available >= 430. || !animated {
            row = row.child(self.button(Info, Icon::Info, self.info, ui, cx));
        }
        row.child(self.button(
            Fullscreen,
            if window.is_fullscreen() {
                Icon::Restore
            } else {
                Icon::Full
            },
            false,
            ui,
            cx,
        ))
        .child(
            ui.tool(
                "more",
                Icon::More,
                ui.t("More actions", "更多操作"),
                self.popup.is_some(),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                let area = window.viewport_size();
                this.show_menu(
                    Page::Main,
                    [
                        f32::from(area.width) / 2. - 80.,
                        f32::from(area.height) - 60.,
                    ],
                    cx,
                );
            })),
        )
    }

    pub(super) fn info_panel(
        &self,
        ui: Ui,
        display: &Displayed,
        placement: Placement,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (w, h) = display.dimensions();
        let photo = &display.photo;
        let length = if photo.bytes >= 1024 * 1024 {
            format!("{:.2} MiB", photo.bytes as f64 / 1048576.)
        } else {
            format!("{:.1} KiB", photo.bytes as f64 / 1024.)
        };
        let filename = self
            .path
            .as_deref()
            .and_then(|p| p.file_name())
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let format = match photo.format {
            lumaview::decode::Format::Raster(image::ImageFormat::Png)
                if display.pixels.frame_count() > 1 =>
            {
                "APNG".into()
            }
            format => format.to_string(),
        };
        let mut content = div()
            .id("metadata")
            .max_h(px(
                (f32::from(window.viewport_size().height) - 160.).max(95.)
            ))
            .overflow_y_scroll()
            .pb_1()
            .text_size(px(13.))
            .child(pair(ui, ui.t("Format", "格式"), format))
            .child(pair(ui, ui.t("Dimensions", "尺寸"), format!("{w} × {h}")))
            .child(pair(ui, ui.t("File size", "文件大小"), length))
            .child(pair(
                ui,
                ui.t("Zoom", "缩放"),
                format!("{:.1}%", placement.scale * 100.),
            ));
        use lumaview::decode::ColorStatus;
        let profile = match photo.color {
            ColorStatus::IccToSrgb => Some("ICC → sRGB"),
            ColorStatus::UnappliedIcc => Some(ui.t("ICC not applied", "ICC 未应用")),
            ColorStatus::Default => None,
        };
        if let Some(value) = profile {
            content = content.child(pair(ui, ui.t("Color", "色彩"), value.to_owned()));
        }
        if display.pixels.frame_count() > 1 {
            content = content.child(pair(
                ui,
                ui.t("Frame", "帧"),
                format!("{} / {}", display.frame + 1, display.pixels.frame_count()),
            ));
        }
        let mut cursor = coords(window.mouse_position());
        if self.reference.is_some() {
            cursor[0] -= self.pane_width(window) + 1.;
        }
        let detail = self
            .space(window)
            .and_then(|space| display.visible_detail(placement, space));
        if let Some([x, y]) = placement.pixel_at(cursor, [w, h])
            && let Some(([r, g, b, a], preview)) = display.sample(x, y, detail)
        {
            content = content
                .child(pair(ui, ui.t("Position", "坐标"), format!("{x}, {y}")))
                .child(pair(
                    ui,
                    if preview {
                        ui.t("Preview RGBA", "预览 RGBA")
                    } else {
                        "RGBA"
                    },
                    format!("#{r:02X}{g:02X}{b:02X}{a:02X}"),
                ));
        }
        if let Some(entries) = &self.metadata
            && !entries.is_empty()
        {
            use lumaview::metadata::Field;
            content = content.child(div().mt_2().mb_2().h(px(1.)).bg(rgb(ui.edge)));
            for (field, value) in entries.iter() {
                let label = match field {
                    Field::Make => ui.t("Make", "厂商"),
                    Field::Camera => ui.t("Camera", "相机"),
                    Field::Lens => ui.t("Lens", "镜头"),
                    Field::Taken => ui.t("Captured", "拍摄时间"),
                    Field::Exposure => ui.t("Exposure", "曝光时间"),
                    Field::Aperture => ui.t("Aperture", "光圈"),
                    Field::Iso => "ISO",
                    Field::FocalLength => ui.t("Focal length", "焦距"),
                    Field::Orientation => ui.t("EXIF orientation", "EXIF 方向"),
                };
                content = content.child(pair(ui, label, value.clone()));
            }
        }
        ui.surface()
            .absolute()
            .top(px(16.))
            .right(px(16.))
            .w(px(284.))
            .px(px(15.))
            .py(px(12.))
            .occlude()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .mb_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(filename),
                    )
                    .child(
                        ui.tool(
                            "dismiss-info",
                            Icon::Close,
                            ui.t("Close information", "关闭信息"),
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.info = false;
                            cx.notify();
                        })),
                    ),
            )
            .child(content)
    }
}

fn pair(ui: Ui, label: &'static str, value: String) -> Div {
    div()
        .flex()
        .h(px(25.))
        .items_center()
        .justify_between()
        .gap_2()
        .child(div().text_color(rgb(ui.muted)).child(label))
        .child(div().min_w_0().truncate().child(value))
}

impl Displayed {
    fn sample(&self, x: u32, y: u32, detail: Option<&super::Detail>) -> Option<([u8; 4], bool)> {
        let (w, h) = self.dimensions();
        let (pixels, index, x, y, width, preview) = if let Some(detail) = detail
            && detail.region.contains(lumaview::region::Region {
                x,
                y,
                width: 1,
                height: 1,
            }) {
            let r = detail.region;
            (&detail.pixels, 0, x - r.x, y - r.y, r.width, false)
        } else {
            let size = self.pixels.size(self.frame);
            let (dw, dh) = (u32::from(size.width), u32::from(size.height));
            let x = (u64::from(x) * u64::from(dw) / u64::from(w)) as u32;
            let y = (u64::from(y) * u64::from(dh) / u64::from(h)) as u32;
            (&self.pixels, self.frame, x, y, dw, (w, h) != (dw, dh))
        };
        let i = (y as usize * width as usize + x as usize) * 4;
        let [b, g, r, a]: [u8; 4] = pixels.as_bytes(index)?.get(i..i + 4)?.try_into().ok()?;
        Some(([r, g, b, a], preview))
    }
}
