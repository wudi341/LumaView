//! The eight lossless symmetries of a rectangular image. Operations are
//! relative to the screen, so rotating after a reflection reverses the turn.
use image::{ImageBuffer, Rgba, RgbaImage, imageops};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Transform {
    pub(crate) quarter_turns: u8,
    pub(crate) mirror: bool,
}

impl From<image::metadata::Orientation> for Transform {
    fn from(orientation: image::metadata::Orientation) -> Self {
        use image::metadata::Orientation::*;
        let id = Self::default();
        match orientation {
            NoTransforms => id,
            Rotate90 => id.turn(true),
            Rotate180 => id.turn(true).turn(true),
            Rotate270 => id.turn(false),
            FlipHorizontal => id.horizontal(),
            FlipVertical => id.vertical(),
            Rotate90FlipH => id.turn(true).horizontal(),
            Rotate270FlipH => id.turn(false).horizontal(),
        }
    }
}

impl Transform {
    pub fn turn(self, clockwise: bool) -> Self {
        let step = if clockwise ^ self.mirror { 1 } else { 3 };
        Self {
            quarter_turns: (self.quarter_turns + step) % 4,
            ..self
        }
    }

    pub fn horizontal(self) -> Self {
        Self {
            mirror: !self.mirror,
            ..self
        }
    }
    pub fn vertical(self) -> Self {
        self.turn(true).turn(true).horizontal()
    }

    pub fn dimensions(self, (w, h): (u32, u32)) -> (u32, u32) {
        if self.quarter_turns % 2 == 1 {
            (h, w)
        } else {
            (w, h)
        }
    }

    /// Read directly from the immutable base texture. Only the result is
    /// allocated, regardless of how many quarter turns preceded this call.
    pub fn apply(self, pixels: &[u8], w: u32, h: u32) -> Option<RgbaImage> {
        let src = ImageBuffer::<Rgba<u8>, _>::from_raw(w, h, pixels)?;
        let mut dst = match self.quarter_turns {
            1 => imageops::rotate90(&src),
            2 => imageops::rotate180(&src),
            3 => imageops::rotate270(&src),
            _ if self.mirror => return Some(imageops::flip_horizontal(&src)),
            _ => return RgbaImage::from_raw(w, h, pixels.to_owned()),
        };
        if self.mirror {
            imageops::flip_horizontal_in_place(&mut dst);
        }
        Some(dst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compositions_are_screen_relative() {
        let id = Transform::default();
        let rotated = id.turn(true);
        assert_eq!(rotated.turn(false), id);
        assert_eq!(rotated.turn(true).turn(true).turn(true), id);
        assert_eq!(id.horizontal().vertical(), rotated.turn(true));
        assert_eq!(id.horizontal().turn(true), id.turn(false).horizontal());
        let src = RgbaImage::from_fn(3, 2, |x, y| Rgba([(y * 3 + x) as u8, 10, 20, 255]));
        for op in [
            id,
            id.horizontal(),
            id.vertical(),
            rotated,
            rotated.horizontal(),
            rotated.vertical(),
            id.turn(false),
            rotated.turn(true),
        ] {
            let dst = op.apply(&src, 3, 2).expect("valid buffer");
            assert_eq!(dst.dimensions(), op.dimensions((3, 2)));
            assert_eq!(
                op.turn(true).apply(&src, 3, 2),
                Some(imageops::rotate90(&dst))
            );
            assert_eq!(
                op.vertical().apply(&src, 3, 2),
                Some(imageops::flip_vertical(&dst))
            );
        }
    }
}
