use super::{Viewer, loader};
use crate::{preferences::Preferences, ui::Ui};
use gpui::{ClipboardItem, Context, Window, prelude::*};
use lumaview::catalog::Step;
use std::time::{Duration, Instant};

impl Viewer {
    pub(super) fn read_metadata(&mut self, cx: &mut Context<Self>) {
        if self.display.is_none()
            || !self.info
            || self.jobs.metadata.is_some()
            || self.metadata.is_some()
            || self.jobs.load.is_some()
        {
            return;
        }
        let (Some(path), Some(display)) = (self.path.clone(), self.display.as_ref()) else {
            return;
        };
        if let Some(fields) = &display.photo.metadata {
            self.metadata = Some(fields.clone());
            return;
        }
        let stamp = display.photo.stamp;
        let task = cx.background_spawn(async move {
            if stamp.is_none() || loader::Stamp::read(&path).ok() != stamp {
                return Vec::new();
            }
            let fields = lumaview::metadata::read(&path);
            if loader::Stamp::read(&path).ok() == stamp {
                fields
            } else {
                Vec::new()
            }
        });
        self.jobs.metadata = Some(cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |this, cx| {
                this.metadata = Some(std::sync::Arc::new(result));
                this.jobs.metadata = None;
                if this.info {
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn message(&mut self, text: &str, window: &Window, cx: &mut Context<Self>) {
        self.notice = Some(text.to_owned());
        let timer = cx.background_executor().timer(Duration::from_secs(2));
        self.jobs.notice = Some(cx.spawn_in(window, async move |view, cx| {
            timer.await;
            let _ = view.update(cx, |this, cx| {
                this.notice = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn wake(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.last_motion = Instant::now();
        if !self.controls || self.fade.is_some() {
            self.controls = true;
            self.fade = None;
            cx.notify();
        }
        if self.jobs.hide.is_some() {
            return;
        }
        let idle = Duration::from_millis(1800);
        self.jobs.hide = Some(cx.spawn_in(window, async move |view, cx| {
            let mut wait = idle;
            loop {
                cx.background_executor().timer(wait).await;
                let Ok(remaining) = view.update(cx, |this, cx| {
                    let remaining = idle.saturating_sub(this.last_motion.elapsed());
                    if remaining.is_zero() {
                        this.jobs.hide = None;
                        if !this.over_controls && this.popup.is_none() {
                            this.fade = Some(Instant::now());
                            cx.notify();
                        }
                    }
                    remaining
                }) else {
                    break;
                };
                if remaining.is_zero() {
                    break;
                }
                wait = remaining;
            }
        }));
    }

    pub(super) fn schedule_slide(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.jobs.slide = None;
        if !self.slideshow || !window.is_visible() {
            return;
        }
        if self.catalog.len() < 2 {
            self.slideshow = false;
            return;
        }
        let seconds = Preferences::get(cx).slideshow_secs;
        let timer = cx
            .background_executor()
            .timer(Duration::from_secs(seconds.into()));
        self.jobs.slide = Some(cx.spawn_in(window, async move |view, cx| {
            timer.await;
            let _ = view.update_in(cx, |this, window, cx| {
                if this.popup.is_some() || this.jobs.load.is_some() {
                    this.schedule_slide(window, cx);
                } else if this
                    .catalog
                    .target(Step::Next, Preferences::get(cx).wrap)
                    .is_some()
                {
                    this.step(Step::Next, window, cx);
                } else {
                    this.slideshow = false;
                    this.jobs.slide = None;
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn copy_path(&mut self, window: &Window, cx: &mut Context<Self>) {
        let ui = Ui::get(window, cx);
        if let Some(path) = &self.path {
            if let Some(value) = path.to_str() {
                cx.write_to_clipboard(ClipboardItem::new_string(value.to_owned()));
                self.message(ui.t("Path copied", "已复制路径"), window, cx);
            } else {
                self.message(
                    ui.t("Path cannot be copied as text", "此路径无法以文本形式复制"),
                    window,
                    cx,
                );
            }
        }
    }

    pub(super) fn copy_image(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.jobs.load.is_some() || self.jobs.transform.is_some() {
            return;
        }
        let (Some(path), Some(display)) = (self.path.clone(), self.display.as_ref()) else {
            return;
        };
        let (photo, op, index) = (display.photo.clone(), display.applied, display.frame);
        let work =
            cx.background_spawn(async move { loader::clipboard(path, photo, op, index).await });
        self.jobs.copy = Some(cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.copy = None;
                let ui = Ui::get(window, cx);
                let text = match result {
                    Ok(preview) => {
                        if preview {
                            ui.t("Reduced image copied", "已复制缩小后的图片")
                        } else {
                            ui.t("Image copied", "已复制图片")
                        }
                    }
                    #[cfg(target_os = "linux")]
                    Err(ref error)
                        if std::env::var_os("WAYLAND_DISPLAY").is_some()
                            && error
                                .downcast_ref::<std::io::Error>()
                                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
                    {
                        ui.t(
                            "Install wl-clipboard to copy images here",
                            "当前桌面复制图片需要 wl-clipboard",
                        )
                    }
                    Err(_) => ui.t("Could not copy image", "未能复制图片"),
                };
                this.message(text, window, cx);
            });
        }));
    }
}
