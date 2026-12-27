#![forbid(unsafe_code)]
//! Image viewer primitives independent of the window system.
use image::ImageFormat;

/// Only allow formats with an explicitly enabled viewer path, even when
/// Cargo unifies additional codec features brought in by the UI framework.
pub fn supported(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Jpeg
            | ImageFormat::Png
            | ImageFormat::WebP
            | ImageFormat::Bmp
            | ImageFormat::Gif
            | ImageFormat::Tiff
            | ImageFormat::Ico
    )
}

pub mod cache;
pub mod catalog;
pub mod command;
pub mod config;
pub mod decode;
pub mod geometry;
pub mod metadata;
pub mod region;
pub mod transform;
