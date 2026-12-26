use super::{Displayed, Photo, Viewer};
use gpui::{Context, PathPromptOptions, RenderImage, Window, prelude::*};
use image::Frame;
use lumaview::{
    catalog::{Catalog, Step},
    decode,
    geometry::View,
    transform::Transform,
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

enum Scan {
    File(PathBuf),
    Progress(usize),
    Complete(std::io::Result<Catalog>),
}

impl Viewer {
    pub fn open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs.load = None;
        self.jobs.transform = None;
        self.jobs.animation = None;
        self.path = None;
        self.catalog = Catalog::default();
        self.scanning = Some(0);
        self.error = None;
        self.clear_display(window, cx);
        window.set_window_title("LumaView");

        let (send, receive) = async_channel::bounded(4);
        cx.background_spawn(async move {
            let path = std::path::absolute(&path).unwrap_or(path);
            let folder = path.is_dir();
            if !folder && send.send(Scan::File(path.clone())).await.is_err() {
                return;
            }
            let dir = if folder {
                &path
            } else {
                path.parent().unwrap_or(Path::new("."))
            };
            let catalog = Catalog::scan(dir, (!folder).then_some(path.as_path()), |count| {
                if folder {
                    let _ = send.try_send(Scan::Progress(count));
                }
                !send.is_closed()
            });
            let _ = send.send(Scan::Complete(catalog)).await;
        })
        .detach();

        // Replacing this task drops the receiver. The worker notices at its
        // next batch boundary and no result from that directory can be shown.
        self.jobs.scan = Some(cx.spawn_in(window, async move |view, cx| {
            while let Ok(event) = receive.recv().await {
                if view
                    .update_in(cx, |this, window, cx| {
                        match event {
                            Scan::File(path) => this.load(path, window, cx),
                            Scan::Progress(count) => this.scanning = Some(count),
                            Scan::Complete(result) => {
                                this.scanning = None;
                                match result {
                                    Ok(catalog) => {
                                        this.catalog = catalog;
                                        if this.path.is_none() {
                                            if let Some(first) = this.catalog.current() {
                                                this.load(first.to_owned(), window, cx);
                                            } else {
                                                this.error = Some(
                                                    "No supported images in this folder".into(),
                                                );
                                            }
                                        }
                                        this.title(window);
                                    }
                                    Err(_) if this.path.is_none() => {
                                        this.error = Some("Cannot read this folder".into())
                                    }
                                    Err(_) => {} // A readable file can live in an unlistable directory.
                                }
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn title(&self, window: &mut Window) {
        if let Some(path) = &self.path {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let count = if self.catalog.len() > 1 {
                format!("  ({}/{})", self.catalog.index() + 1, self.catalog.len())
            } else {
                String::new()
            };
            window.set_window_title(&format!("{name}{count}  —  LumaView"));
        }
    }

    fn clear_display(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(display) = self.display.take() {
            cx.drop_image(display.pixels, Some(window));
        }
    }

    pub(super) fn step(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.catalog.target(step, true)
            && let Some(path) = self.catalog.select(index)
        {
            self.load(path, window, cx);
        }
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.path = Some(path.clone());
        self.title(window);
        self.error = None;
        self.drag = None;
        self.jobs.transform = None;
        self.jobs.animation = None;
        self.transform = Transform::default();
        let work = cx.background_spawn(async move { decode::load(&path).map(Photo::from) });
        self.jobs.load = Some(cx.spawn_in(window, async move |view, cx| {
            let result = work.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.load = None;
                this.clear_display(window, cx);
                this.view = View::default();
                match result {
                    Ok(photo) => {
                        this.display = Some(Displayed::new(photo));
                        this.play(window, cx);
                    }
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn transform(&mut self, op: Transform, window: &mut Window, cx: &mut Context<Self>) {
        if self.jobs.load.is_some() {
            return;
        }
        let Some(display) = &self.display else { return };
        self.transform = op;
        let base = display.photo.base.clone();
        let job = cx.background_spawn(async move {
            if op == Transform::default() {
                return Some(base);
            }
            let mut frames = Vec::with_capacity(base.frame_count());
            for index in 0..base.frame_count() {
                let size = base.size(index);
                let changed =
                    op.apply(base.as_bytes(index)?, size.width.into(), size.height.into())?;
                frames.push(Frame::from_parts(changed, 0, 0, base.delay(index)));
            }
            Some(Arc::new(RenderImage::new(frames)))
        });
        self.jobs.transform = Some(cx.spawn_in(window, async move |view, cx| {
            let pixels = job.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.jobs.transform = None;
                if let (Some(pixels), Some(display)) = (pixels, this.display.as_mut()) {
                    let old = std::mem::replace(&mut display.pixels, pixels);
                    if !Arc::ptr_eq(&display.pixels, &old) {
                        cx.drop_image(old, Some(window));
                    }
                    display.applied = op;
                    this.view = View::default();
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(display) = &self.display else { return };
        if display.pixels.frame_count() < 2 {
            return;
        }
        let mut delay = Duration::from(display.pixels.delay(display.frame));
        self.jobs.animation = Some(cx.spawn_in(window, async move |view, cx| {
            loop {
                let wait = if delay < Duration::from_millis(11) {
                    Duration::from_millis(100)
                } else {
                    delay
                };
                cx.background_executor().timer(wait).await;
                let Ok(Some(next)) = view.update_in(cx, |this, _, cx| {
                    this.advance_frame(true, cx);
                    let d = this.display.as_ref()?;
                    Some(Duration::from(d.pixels.delay(d.frame)))
                }) else {
                    break;
                };
                delay = next;
            }
        }));
    }

    pub(super) fn advance_frame(&mut self, forward: bool, cx: &mut Context<Self>) {
        if let Some(display) = &mut self.display {
            let n = display.pixels.frame_count();
            display.frame = (display.frame + if forward { 1 } else { n - 1 }) % n;
            cx.notify();
        }
    }
    pub(super) fn pick(&mut self, directory: bool, window: &mut Window, cx: &mut Context<Self>) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: !directory,
            directories: directory,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |view, cx| {
            let outcome = match selection.await {
                Ok(Ok(paths)) => Ok(paths.and_then(|mut paths| paths.pop())),
                #[cfg(target_os = "linux")]
                _ => cx
                    .background_spawn(async move { crate::platform::gtk_picker(directory) })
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
}
