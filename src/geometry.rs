//! View geometry in logical window units. A zoom of 1 maps each original
//! image pixel to exactly one physical display pixel, including Retina.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Zoom {
    #[default]
    Auto,
    Fit,
    Scale(f32),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub zoom: Zoom,
    offset: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Space {
    pub viewport: [f32; 2],
    pub image: [u32; 2],
    pub dpi: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub origin: [f32; 2],
    pub extent: [f32; 2],
    pub scale: f32,
}

impl Space {
    pub fn center(self) -> [f32; 2] {
        self.viewport.map(|v| v / 2.)
    }

    pub fn fit(self) -> f32 {
        let [width, height] = self.image.map(|v| v.max(1) as f32);
        (self.viewport[0].max(1.) / width).min(self.viewport[1].max(1.) / height) * self.dpi
    }
}

impl View {
    pub fn reset(&mut self, zoom: Zoom) {
        *self = Self {
            zoom,
            offset: [0.; 2],
        };
    }

    pub fn place(self, space: Space) -> Placement {
        let scale = match self.zoom {
            Zoom::Auto => space.fit().min(1.),
            Zoom::Fit => space.fit(),
            Zoom::Scale(value) => value,
        };
        let extent = space.image.map(|v| v as f32 * scale / space.dpi);
        let origin = std::array::from_fn(|i| {
            let half = (space.viewport[i] + extent[i]) / 2.;
            // Preserve the pointer anchor near an edge while keeping enough
            // of each axis reachable by a subsequent drag.
            let limit = (half - 32f32.min(extent[i] / 2.)).max(0.);
            (space.viewport[i] - extent[i]) / 2. + self.offset[i].clamp(-limit, limit)
        });
        Placement {
            origin,
            extent,
            scale,
        }
    }

    pub fn pan(&mut self, space: Space, delta: [f32; 2]) {
        let placement = self.place(space);
        self.offset = std::array::from_fn(|i| {
            placement.origin[i] + placement.extent[i] / 2. - space.center()[i] + delta[i]
        });
    }

    pub fn zoom_at(&mut self, space: Space, point: [f32; 2], factor: f32) {
        if !factor.is_finite() || factor <= 0. {
            return;
        }
        let old = self.place(space);
        let next = (old.scale * factor).clamp(space.fit().min(0.01), space.fit().max(64.));
        let ratio = next / old.scale;
        self.zoom = Zoom::Scale(next);
        self.offset = std::array::from_fn(|i| {
            let old_center = old.origin[i] + old.extent[i] / 2.;
            point[i] - space.center()[i] + (old_center - point[i]) * ratio
        });
    }

    pub fn toggle_original(&mut self, space: Space, point: [f32; 2]) {
        let scale = self.place(space).scale;
        if (scale - 1.).abs() < 1e-4 {
            self.reset(Zoom::Fit);
        } else if space.fit() >= 1. {
            self.reset(Zoom::Scale(1.));
        } else {
            self.zoom_at(space, point, scale.recip());
        }
    }
}

impl Placement {
    pub fn physical_edge(self, dpi: f32) -> u32 {
        let pixels = self.extent[0].max(self.extent[1]) * dpi;
        // Fit and the round trip through logical units can leave an exact
        // 980 px target at 980.00006. Rounding that to 981 needlessly
        // decodes the whole image again. Allow for five f32 operations,
        // each with at most half an epsilon of relative rounding error.
        let whole = pixels.floor();
        if pixels - whole <= 3. * f32::EPSILON * pixels {
            whole as u32
        } else {
            pixels.ceil() as u32
        }
    }

    pub fn pixel_at(self, point: [f32; 2], dimensions: [u32; 2]) -> Option<[u32; 2]> {
        let mut pixel = [0; 2];
        for axis in 0..2 {
            let relative = (point[axis] - self.origin[axis]) / self.extent[axis];
            if !(0.0..1.).contains(&relative) {
                return None;
            }
            pixel[axis] = ((relative * dimensions[axis] as f32) as u32)
                .min(dimensions[axis].saturating_sub(1));
        }
        Some(pixel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SPACE: Space = Space {
        viewport: [800., 600.],
        image: [3200, 1600],
        dpi: 2.,
    };

    #[test]
    fn fit_and_one_to_one_honor_device_pixels() {
        let mut view = View::default();
        assert_eq!(view.place(SPACE).origin, [0., 100.]);
        view.reset(Zoom::Scale(1.));
        assert_eq!(view.place(SPACE).extent, [1600., 800.]);
    }

    #[test]
    fn exact_fit_does_not_request_an_extra_pixel() {
        for zoom in [Zoom::Auto, Zoom::Fit] {
            let mut view = View::default();
            view.reset(zoom);
            for dpi in [1., 1.25, 1.5, 1.75, 2.] {
                for (image, viewport) in
                    [([3840, 2160], [980., 680.]), ([2160, 3840], [680., 980.])]
                {
                    let space = Space {
                        viewport,
                        image,
                        dpi,
                    };
                    assert_eq!(view.place(space).physical_edge(dpi), (980. * dpi) as u32);
                }
            }
        }
    }

    #[test]
    fn real_subpixel_coverage_still_rounds_up() {
        let space = Space {
            viewport: [980., 680.],
            image: [4000, 3000],
            dpi: 2.,
        };
        let mut view = View::default();
        assert_eq!(view.place(space).physical_edge(space.dpi), 1814);
        view.reset(Zoom::Scale(0.25001));
        assert_eq!(view.place(space).physical_edge(space.dpi), 1001);
        view.reset(Zoom::Scale(1.));
        assert_eq!(view.place(space).physical_edge(space.dpi), 4000);
    }

    #[test]
    fn cursor_is_anchored_through_pan_and_zoom() {
        let mut view = View::default();
        let p = [234., 356.];
        view.pan(SPACE, [32., -16.]);
        let before = view.place(SPACE).pixel_at(p, SPACE.image);
        assert!(before.is_some());
        view.zoom_at(SPACE, p, 2.);
        assert_eq!(view.place(SPACE).pixel_at(p, SPACE.image), before);
        view.zoom_at(SPACE, p, 0.5);
        assert_eq!(view.place(SPACE).origin, [32., 84.]);
    }

    #[test]
    fn double_click_and_extreme_interaction_remain_reachable() {
        let mut view = View::default();
        view.toggle_original(SPACE, [100., 200.]);
        assert_eq!(view.place(SPACE).scale, 1.);
        view.toggle_original(SPACE, [100., 200.]);
        assert_eq!(view.zoom, Zoom::Fit);
        view.pan(SPACE, [-1e10, 1e10]);
        let p = view.place(SPACE);
        assert!(p.origin[0] + p.extent[0] >= 32. && p.origin[1] <= 568.);
        assert_eq!(p.pixel_at([810., 0.], SPACE.image), None);
    }
}
