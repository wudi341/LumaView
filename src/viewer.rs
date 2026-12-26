mod browse;
mod input;
mod render;

use gpui::{Context, FocusHandle, Image, ImageFormat, RenderImage, Task, Window};
use lumaview::{
    catalog::Catalog,
    decode::Decoded,
    geometry::{Space, View},
    transform::Transform,
};
use std::{path::PathBuf, sync::Arc};

/// Immutable decoded source. Retained while a display transform is active.
#[derive(Clone)]
struct Photo {
    base: Arc<RenderImage>,
    dimensions: (u32, u32),
    format: image::ImageFormat,
    bytes: u64,
}

impl From<Decoded> for Photo {
    fn from(decoded: Decoded) -> Self {
        Self {
            base: Arc::new(RenderImage::new(decoded.frames)),
            dimensions: decoded.dimensions,
            format: decoded.format,
            bytes: decoded.file_bytes,
        }
    }
}

struct Displayed {
    photo: Photo,
    pixels: Arc<RenderImage>,
    applied: Transform,
    frame: usize,
}

impl Displayed {
    fn new(photo: Photo) -> Self {
        Self {
            pixels: photo.base.clone(),
            photo,
            applied: Transform::default(),
            frame: 0,
        }
    }
    fn dimensions(&self) -> (u32, u32) {
        self.applied.dimensions(self.photo.dimensions)
    }
}

#[derive(Default)]
struct Jobs {
    scan: Option<Task<()>>,
    load: Option<Task<()>>,
    transform: Option<Task<()>>,
    animation: Option<Task<()>>,
}

pub struct Viewer {
    focus: FocusHandle,
    logo: Arc<Image>,
    path: Option<PathBuf>,
    catalog: Catalog,
    display: Option<Displayed>,
    transform: Transform,
    view: View,
    drag: Option<[f32; 2]>,
    external_path: Option<PathBuf>,
    jobs: Jobs,
    scanning: Option<usize>,
    error: Option<String>,
    info: bool,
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
            catalog: Catalog::default(),
            path: None,
            display: None,
            transform: Transform::default(),
            view: View::default(),
            drag: None,
            external_path: None,
            jobs: Jobs::default(),
            scanning: None,
            error: None,
            info: false,
        };
        if let Some(path) = path {
            viewer.open(path, window, cx);
        }
        viewer
    }

    fn space(&self, window: &Window) -> Option<Space> {
        let (w, h) = self.display.as_ref()?.dimensions();
        let area = window.viewport_size();
        Some(Space {
            viewport: [area.width.into(), area.height.into()],
            image: [w, h],
            dpi: window.scale_factor(),
        })
    }
}
