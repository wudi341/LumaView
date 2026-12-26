//! Axis-aligned rectangles in original pixels. Used to paint a sharp crop
//! instead of a retained preview without uploading the whole photo at 1:1.
use crate::{
    geometry::{Placement, Space},
    transform::Transform,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Region {
    /// Request source pixels only when the preview is being enlarged.
    /// A fit view on a high-DPI display can exceed 50% while a reduced
    /// JPEG already has more pixels than the entire physical window.
    pub fn detail(placement: Placement, space: Space, preview_edge: u32) -> Option<(Self, Self)> {
        let source_edge = space.image[0].max(space.image[1]);
        if source_edge <= 3072
            || placement.scale < 0.5
            || preview_edge >= source_edge.min(placement.physical_edge(space.dpi))
        {
            return None;
        }
        let visible = Self::visible(placement, space, 0)?;
        let padded = Self::visible(placement, space, 160)?;
        // When the whole source would be needed, use the normal upgrade
        // path. It replaces the preview and can be shared by the cache.
        (padded.suitable() && [padded.width, padded.height] != space.image)
            .then_some((visible, padded))
    }

    pub fn visible(placement: Placement, space: Space, margin: u32) -> Option<Self> {
        let bounds = |i: usize| {
            let factor = space.image[i] as f32 / placement.extent[i];
            let from = ((-placement.origin[i] * factor).floor() as u32).saturating_sub(margin);
            let to = (((space.viewport[i] - placement.origin[i]) * factor).ceil() as u32)
                .saturating_add(margin)
                .min(space.image[i]);
            (from, to.saturating_sub(from))
        };
        let (x, width) = bounds(0);
        let (y, height) = bounds(1);
        (width > 0 && height > 0).then_some(Self {
            x,
            y,
            width,
            height,
        })
    }

    pub fn contains(self, inner: Self) -> bool {
        self.x <= inner.x
            && self.y <= inner.y
            && self.x.saturating_add(self.width) >= inner.x.saturating_add(inner.width)
            && self.y.saturating_add(self.height) >= inner.y.saturating_add(inner.height)
    }

    pub fn suitable(self) -> bool {
        self.width > 0
            && self.height > 0
            && self.width.max(self.height) <= 6144
            && u64::from(self.width) * u64::from(self.height) <= 16 * 1024 * 1024
    }

    /// Map a displayed crop back through a lossless rotation and reflection.
    pub fn source(self, op: Transform, dimensions: (u32, u32)) -> Option<Self> {
        let (w, h) = dimensions;
        let (dw, dh) = op.dimensions(dimensions);
        if self.x.checked_add(self.width)? > dw || self.y.checked_add(self.height)? > dh {
            return None;
        }
        let x = if op.mirror {
            dw - self.x - self.width
        } else {
            self.x
        };
        let y = self.y;
        let (a, b) = (self.width, self.height);
        let (x, y, width, height) = match op.quarter_turns {
            1 => (y, h - x - a, b, a),
            2 => (w - x - a, h - y - b, a, b),
            3 => (w - y - b, x, b, a),
            _ => (x, y, a, b),
        };
        Some(Self {
            x,
            y,
            width,
            height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{View, Zoom};
    use image::{Rgba, RgbaImage, imageops};

    #[test]
    fn a_retina_fit_keeps_the_preview_until_zoom_requires_source_pixels() {
        let space = Space {
            image: [3840, 2160],
            viewport: [980., 680.],
            dpi: 2.,
        };
        let mut view = View::default();
        let fit = view.place(space);
        assert!(fit.scale > 0.5);
        assert_eq!(Region::detail(fit, space, 2400), None);
        view.reset(Zoom::Scale(1.));
        let (shown, crop) = Region::detail(view.place(space), space, 2400).expect("1:1 crop");
        assert_eq!([shown.width, shown.height], [1960, 1360]);
        assert_eq!([crop.width, crop.height], [2280, 1680]);
        assert!(crop.contains(shown));
        assert_eq!(Region::detail(view.place(space), space, 3840), None);
        view.reset(Zoom::Fit);
        assert_eq!(Region::detail(view.place(space), space, 2400), None);
    }

    #[test]
    fn full_frame_upgrades_and_capped_giant_previews_take_distinct_paths() {
        let mut space = Space {
            image: [4000, 3000],
            viewport: [3840., 2880.],
            dpi: 1.,
        };
        let mut view = View::default();
        view.reset(Zoom::Scale(1.));
        // Margins would expand this crop to the whole file.
        assert_eq!(Region::detail(view.place(space), space, 2000), None);
        space.image = [12000, 8000];
        // A full-size texture would exceed the edge cap. 1:1 must still work.
        assert!(Region::detail(view.place(space), space, 8192).is_some());
        view.reset(Zoom::Scale(0.4));
        assert_eq!(Region::detail(view.place(space), space, 2400), None);
    }

    #[test]
    fn crops_match_full_transforms_for_all_eight_symmetries() {
        let source = RgbaImage::from_fn(12, 9, |x, y| Rgba([x as u8, y as u8, 45, 255]));
        let crop = Region {
            x: 2,
            y: 1,
            width: 4,
            height: 6,
        };
        for exif in 1..=8 {
            let op = Transform::from(
                image::metadata::Orientation::from_exif(exif).expect("standard orientation"),
            );
            let rect = crop.source(op, source.dimensions()).expect("valid");
            let part =
                imageops::crop_imm(&source, rect.x, rect.y, rect.width, rect.height).to_image();
            let transformed = op.apply(&source, 12, 9).expect("full");
            let expected = imageops::crop_imm(&transformed, 2, 1, 4, 6).to_image();
            assert_eq!(op.apply(&part, rect.width, rect.height), Some(expected));
        }
    }
}
