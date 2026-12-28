//! Shared integer area filtering and original-pixel crops for bounded row decoders.
use super::Cancel;
use crate::region::Region;
use anyhow::{Context, Result};
use image::RgbaImage;

pub(super) trait Scanlines {
    /// Width, height and tightly packed 8-bit channels after format expansion.
    fn layout(&self) -> (u32, u32, usize);
    fn next(&mut self, cancel: &Cancel) -> Result<&[u8]>;

    fn skip(&mut self, count: u32, cancel: &Cancel) -> Result<()> {
        for _ in 0..count {
            self.next(cancel)?;
        }
        Ok(())
    }

    fn crop(&mut self, area: Region, cancel: &Cancel) -> Result<RgbaImage> {
        let (_, _, channels) = self.layout();
        let mut out = RgbaImage::new(area.width, area.height);
        let start = area.x as usize * channels;
        let end = start + area.width as usize * channels;
        self.skip(area.y, cancel)?;
        for dst in out.rows_mut() {
            let row = self.next(cancel)?;
            for (slot, data) in dst.zip(row[start..end].chunks_exact(channels)) {
                slot.0 = rgba(data);
            }
        }
        Ok(out)
    }

    fn preview(&mut self, edge: u32, cancel: &Cancel) -> Result<RgbaImage> {
        let (w, h, channels) = self.layout();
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
            if channels == 3 && w >= dw * 2 {
                opaque_rgb(row, w, &mut reduced);
            } else {
                horizontal(row, channels, w, &mut reduced);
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
                    let divisor = sum[3].max(1);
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
fn rgba(data: &[u8]) -> [u8; 4] {
    match *data {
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
fn horizontal(row: &[u8], channels: usize, width: u32, dest: &mut [[u64; 4]]) {
    let step = dest.len() as u32;
    let mut next = 0;
    let mut remaining = width;
    let mut sum = [0; 4];
    for data in row.chunks_exact(channels) {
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
    let step = dest.len() as u32;
    let mut next = 0;
    let mut remaining = width;
    let mut whole = [0u32; 3];
    let mut carry = [0u32; 3];
    for pixel in row.as_chunks::<3>().0 {
        let rgb = pixel.map(u32::from);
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
            // Total coverage is width, at most 65,535. The channel's
            // weighted sum before multiplying by alpha fits in 24 bits.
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
