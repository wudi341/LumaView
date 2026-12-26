//! Keep thumbnail, preview, 1:1 and clipboard colors consistent. Our render
//! buffer is straight-alpha BGRA. HEIF already targets sRGB in heifer.
use super::Cancel;
use anyhow::{Context, Result};
use moxcms::{ColorProfile, Layout, ParsingOptions, Transform8BitExecutor, TransformOptions};
use std::sync::Arc;

const MAX_PROFILE: usize = 1024 * 1024;
const BLOCK: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorStatus {
    Default,
    IccToSrgb,
    UnappliedIcc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Order {
    Bgra,
    Rgba,
}

pub(super) struct Conversion {
    pub status: ColorStatus,
    transform: Option<Arc<Transform8BitExecutor>>,
    scratch: Vec<u8>,
}

fn rgb_transform(bytes: &[u8]) -> Option<Arc<Transform8BitExecutor>> {
    // Limit both the input and the tag count. Tags can share the same payload.
    if bytes.len() > MAX_PROFILE || u32::from_be_bytes(bytes.get(128..132)?.try_into().ok()?) > 128
    {
        return None;
    }
    let profile = ColorProfile::new_from_slice_with_options(
        bytes,
        ParsingOptions {
            max_profile_size: MAX_PROFILE + 1,
            max_allowed_clut_size: 512 * 1024,
            max_allowed_trc_size: 8192,
        },
    )
    .ok()?;
    // An already converted CMYK/gray decoder buffer is not source ink data.
    if !profile.is_matrix_shaper() {
        return None;
    }
    profile
        .create_transform_8bit(
            Layout::Rgba,
            &ColorProfile::new_srgb(),
            Layout::Rgba,
            TransformOptions {
                rendering_intent: moxcms::RenderingIntent::RelativeColorimetric,
                allow_use_cicp_transfer: false,
                ..Default::default()
            },
        )
        .ok()
}

impl Conversion {
    pub fn new(bytes: Option<Vec<u8>>) -> Self {
        Self::from_slice(bytes.as_deref())
    }

    pub fn from_slice(bytes: Option<&[u8]>) -> Self {
        let transform = bytes.and_then(rgb_transform);
        let status = if transform.is_some() {
            ColorStatus::IccToSrgb
        } else if bytes.is_some() {
            ColorStatus::UnappliedIcc
        } else {
            ColorStatus::Default
        };
        Self {
            status,
            transform,
            scratch: Vec::new(),
        }
    }

    pub fn write_bgra(
        &mut self,
        pixels: &mut image::RgbaImage,
        order: Order,
        cancel: &Cancel,
    ) -> Result<()> {
        if self.transform.is_none() && order == Order::Bgra {
            return cancel.check();
        }
        for block in pixels.as_mut().chunks_mut(BLOCK) {
            cancel.check()?;
            let Some(transform) = self.transform.as_ref() else {
                swap_rb(block);
                continue;
            };
            if order == Order::Bgra {
                swap_rb(block);
            }
            self.scratch.resize(block.len(), 0);
            transform
                .transform(block, &mut self.scratch)
                .context("Cannot convert image colors")?;
            for (out, converted) in block
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(self.scratch.as_chunks::<4>().0)
            {
                *out = [converted[2], converted[1], converted[0], out[3]];
            }
        }
        Ok(())
    }
}

fn swap_rb(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
}
