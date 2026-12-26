use gpui::{
    Context, ExternalPaths, FocusHandle, FontWeight, Image, ImageFormat, KeyDownEvent, ObjectFit,
    PathPromptOptions, RenderImage, Task, Window, div, img, prelude::*, px, rgb,
};
use lumaview::decode;
use std::{path::PathBuf, sync::Arc};

pub struct Viewer {
    focus: FocusHandle,
    logo: Arc<Image>,
    image: Option<Arc<RenderImage>>,
    error: Option<String>,
    loading: Option<Task<()>>,
}

impl Viewer {
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut viewer = Self {
            focus,
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Svg,
                include_bytes!("../assets/lumaview.svg").to_vec(),
            )),
            image: None,
            error: None,
            loading: None,
        };
        if let Some(path) = path {
            viewer.open(path, window, cx);
        }
        viewer
    }

    fn open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let title = path.file_name().unwrap_or_default().to_string_lossy();
        window.set_window_title(&format!("{title}  —  LumaView"));
        self.error = None;
        let work = cx.background_spawn(async move { decode::load(&path) });
        // Replacing the task cancels delivery of an older request.
        self.loading = Some(cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |viewer, window, cx| {
                viewer.loading = None;
                if let Some(previous) = viewer.image.take() {
                    cx.drop_image(previous, Some(window));
                }
                match result {
                    Ok(data) => viewer.image = Some(Arc::new(RenderImage::new(data.frames))),
                    Err(error) => viewer.error = Some(error.to_string()),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn pick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |view, cx| {
            let outcome = match selection.await {
                Ok(Ok(paths)) => Ok(paths.and_then(|mut paths| paths.pop())),
                #[cfg(target_os = "linux")]
                _ => cx
                    .background_spawn(async { crate::platform::gtk_picker(false) })
                    .await
                    .map_err(|_| ()),
                #[cfg(not(target_os = "linux"))]
                _ => Err(()),
            };
            let _ = view.update_in(cx, |viewer, window, cx| match outcome {
                Ok(Some(file)) => viewer.open(file, window, cx),
                Ok(None) => {}
                Err(()) => {
                    viewer.error = Some("File dialog unavailable. Drop a local image here.".into());
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let primary = if cfg!(target_os = "macos") {
            stroke.modifiers.platform
        } else {
            stroke.modifiers.control
        };
        match (primary, stroke.key.as_str()) {
            (true, "o") => self.pick(window, cx),
            (true, "w") => window.remove_window(),
            (true, "q") => cx.quit(),
            (_, "f11") => window.toggle_fullscreen(),
            (_, "escape") if window.is_fullscreen() => window.toggle_fullscreen(),
            _ => {}
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.0.first() {
                    this.open(path.clone(), window, cx);
                }
            }));
        if let Some(image) = &self.image {
            root = root.child(
                img(image.clone())
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            );
        } else if self.loading.is_some() {
            root = root.child(
                div()
                    .text_sm()
                    .text_color(rgb(0xb4b6c2))
                    .child("Opening image…"),
            );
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
                        .child("Drop an image here to view it"),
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
                        .on_click(cx.listener(|this, _, window, cx| this.pick(window, cx))),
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
