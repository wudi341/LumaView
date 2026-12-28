//! Shared integer area filtering and original-pixel crops for bounded row decoders.
use super::Cancel;
use crate::region::Region;
use anyhow::{Context, Result};
use image::RgbaImage;

pub(super) trait Scanlines {
    /// Width, height and bytes per pixel. Values 1 through 4 are 8-bit
    /// gray, gray-alpha, RGB, RGBA. Six bytes indicate native-endian RGB16.
    fn layout(&self) -> (u32, u32, usize);
    fn next(&mut self, cancel: &Cancel) -> Result<&[u8]>;

    fn skip(&mut self, count: u32, cancel: &Cancel) -> Result<()> {
        for _ in 0..count {
            self.next(cancel)?;
        }
        Ok(())
    }

    fn crop(&mut self, area: Region, cancel: &Cancel) -> Result<RgbaImage> {
        let (_, _, pixel_bytes) = self.layout();
        let mut out = RgbaImage::new(area.width, area.height);
        let start = area.x as usize * pixel_bytes;
        let end = start + area.width as usize * pixel_bytes;
        self.skip(area.y, cancel)?;
        for dst in out.rows_mut() {
            let row = self.next(cancel)?;
            for (slot, data) in dst.zip(row[start..end].chunks_exact(pixel_bytes)) {
                slot.0 = rgba(data);
            }
        }
        Ok(out)
    }

    fn preview(&mut self, edge: u32, cancel: &Cancel) -> Result<RgbaImage> {
        let (w, h, pixel_bytes) = self.layout();
        let longest = w.max(h);
        if longest <= edge {
            return self.crop(
                Region {
                    x: 0,
                    y: 0,
                    width: w,
                    height: h,
                },
                cancel,
            );
        }
        let scaled = |v: u32| ((v * edge + longest / 2) / longest).max(1);
        let (dw, dh) = (scaled(w), scaled(h));
        let mut out = RgbaImage::new(dw, dh);
        let mut sums = vec![[0u64; 4]; dw as usize];
        let mut reduced = vec![[0u64; 4]; dw as usize];
        let mut rows = out.rows_mut();
        let mut remaining = h;
        for _ in 0..h {
            let row = self.next(cancel)?;
            if pixel_bytes == 6 {
                reduce_rgb(row.as_chunks::<6>().0.iter().map(rgb16), w, &mut reduced);
            } else if pixel_bytes == 3 && w >= dw * 2 {
                opaque_rgb(row, w, &mut reduced);
            } else {
                horizontal(row, pixel_bytes, w, &mut reduced);
            }
            let weight = remaining.min(dh);
            for (acc, sample) in sums.iter_mut().zip(&reduced) {
                accumulate(acc, sample, weight);
            }
            remaining -= weight;
            if remaining == 0 {
                let destination = rows.next().context("Invalid row scaling")?;
                let coverage = u64::from(w) * u64::from(h);
                for ((dst, sum), sample) in destination.zip(&mut sums).zip(&reduced) {
                    // All weighted colors are zero when alpha is zero.
                    // Integrate the native 16-bit values before rounding to
                    // the display range. 65535 / 255 is exactly 257.
                    let divisor = sum[3].max(1) * if pixel_bytes == 6 { 257 } else { 1 };
                    for i in 0..3 {
                        dst[i] = ((sum[i] + divisor / 2) / divisor) as u8;
                    }
                    dst[3] = ((sum[3] + coverage / 2) / coverage) as u8;
                    *sum = [0; 4];
                    accumulate(sum, sample, dh - weight);
                }
                remaining = h - (dh - weight);
            }
        }
        Ok(out)
    }
}

#[inline]
fn rgb16(p: &[u8; 6]) -> [u32; 3] {
    std::array::from_fn(|i| u32::from(u16::from_ne_bytes([p[2 * i], p[2 * i + 1]])))
}

#[inline]
fn rgba(data: &[u8]) -> [u8; 4] {
    match *data {
        [a, b, c, d, e, f] => {
            let [r, g, b] = rgb16(&[a, b, c, d, e, f]).map(|v| ((v + 128) / 257) as u8);
            [r, g, b, 255]
        }
        [r, g, b, a] => [r, g, b, a],
        [r, g, b] => [r, g, b, 255],
        [l, a] => [l, l, l, a],
        [l] => [l, l, l, 255],
        _ => [0; 4],
    }
}

#[inline]
fn accumulate(out: &mut [u64; 4], sample: &[u64; 4], weight: u32) {
    for i in 0..4 {
        out[i] += sample[i] * u64::from(weight);
    }
}

/// Box filter with integer coverage. A source pixel spans 'dest.len()'
/// units, a destination pixel 'width'. Weight RGB by alpha before summing
/// so hidden colors cannot bleed into the preview.
fn horizontal(row: &[u8], pixel_bytes: usize, width: u32, dest: &mut [[u64; 4]]) {
    let step = dest.len() as u32;
    let mut next = 0;
    let mut remaining = width;
    let mut sum = [0; 4];
    for data in row.chunks_exact(pixel_bytes) {
        let [r, g, b, a] = rgba(data).map(u64::from);
        let sample = [r * a, g * a, b * a, a];
        let weight = remaining.min(step);
        accumulate(&mut sum, &sample, weight);
        remaining -= weight;
        if remaining == 0 {
            dest[next] = sum;
            next += 1;
            sum = [0; 4];
            accumulate(&mut sum, &sample, step - weight);
            remaining = width - (step - weight);
        }
    }
}

/// With no alpha and several source pixels per output pixel, most of the
/// row only needs three additions per sample. Apply the common weight once
/// and carry the fractional part of the boundary pixel into the next box.
fn opaque_rgb(row: &[u8], width: u32, dest: &mut [[u64; 4]]) {
    reduce_rgb(
        row.as_chunks::<3>().0.iter().map(|rgb| rgb.map(u32::from)),
        width,
        dest,
    );
}

fn reduce_rgb(source: impl Iterator<Item = [u32; 3]>, width: u32, dest: &mut [[u64; 4]]) {
    let step = dest.len() as u32;
    let mut next = 0;
    let mut remaining = width;
    let mut whole = [0u32; 3];
    let mut carry = [0u32; 3];
    for rgb in source {
        if remaining > step {
            for i in 0..3 {
                whole[i] += rgb[i];
            }
            remaining -= step;
            continue;
        }
        let out = &mut dest[next];
        let excess = step - remaining;
        for i in 0..3 {
            // Width and channel values are each at most 65,535.
            // The complete horizontal sum fits in u32 even at 16 bits.
            let value = carry[i] + whole[i] * step + rgb[i] * remaining;
            out[i] = u64::from(value) * 255;
            carry[i] = rgb[i] * excess;
        }
        out[3] = u64::from(width) * 255;
        whole = [0; 3];
        remaining = width - excess;
        next += 1;
    }
}

#[test]
fn opaque_rgb_has_exactly_the_same_area_weights_as_rgba() {
    for width in [2, 3, 7, 37, 64, 129, 3073, 6000, super::MAX_EDGE] {
        let row: Vec<u8> = (0..width)
            .flat_map(|x| [255, (x * 53) as u8, (x % 19) as u8])
            .collect();
        let rgba: Vec<_> = row
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect();
        for count in [1, 2, 7, 31, 679, 980, 2048, width / 2] {
            if count * 2 > width {
                continue;
            }
            let mut reference = vec![[0; 4]; count as usize];
            let mut samples = reference.clone();
            horizontal(&rgba, 4, width, &mut reference);
            opaque_rgb(&row, width, &mut samples);
            assert_eq!(samples, reference, "{width} to {count}");
        }
    }
}

#[test]
fn high_depth_area_filter_preserves_sub_byte_differences() -> anyhow::Result<()> {
    struct Line(Vec<u8>);

    impl Scanlines for Line {
        fn layout(&self) -> (u32, u32, usize) {
            ((self.0.len() / 6) as u32, 1, 6)
        }

        fn next(&mut self, _: &Cancel) -> anyhow::Result<&[u8]> {
            Ok(&self.0)
        }
    }

    // Rounding the red inputs first would average 0 and 1 to 1. Their
    // actual mean is 64.5/257. The two green samples are near half intensity.
    let mut tiny = Line(
        [0u16, 32767, 65535, 129, 32768, 65535]
            .into_iter()
            .flat_map(u16::to_ne_bytes)
            .collect(),
    );
    let cancel = Cancel::default();
    assert_eq!(
        tiny.preview(1, &cancel)?.get_pixel(0, 0).0,
        [0, 128, 255, 255]
    );
    assert_eq!(
        tiny.preview(2, &cancel)?.get_pixel(1, 0).0,
        [1, 128, 255, 255]
    );
    let mut white = Line(vec![255; super::MAX_EDGE as usize * 6]);
    assert_eq!(white.preview(1, &cancel)?.get_pixel(0, 0).0, [255; 4]);
    Ok(())
}
