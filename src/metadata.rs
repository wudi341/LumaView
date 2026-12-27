//! Bounded EXIF summary. No GPS, serial numbers, embedded thumbnails or
//! free-form comments are displayed or persisted.
use exif::{In, Reader, Tag, Value};
use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Make,
    Camera,
    Lens,
    Taken,
    Exposure,
    Aperture,
    Iso,
    FocalLength,
    Orientation,
}

pub type Summary = Vec<(Field, String)>;

pub fn read(path: &Path) -> Summary {
    // Bound the input before passing it to the parser. In particular TIFF
    // containers can make the EXIF library read through the end of the file.
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(file) = File::open(path) else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    if file.take(8 * 1024 * 1024).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let Ok(exif) = Reader::new().read_from_container(&mut Cursor::new(bytes)) else {
        return Vec::new();
    };
    summary(&exif)
}

/// Consume the EXIF block the decoder already has. Retain only the
/// displayable fields, never the original metadata block.
pub(crate) fn from_tiff(data: Option<&[u8]>) -> Summary {
    let Some(bytes) = data.filter(|bytes| bytes.len() <= 256 * 1024) else {
        return Vec::new();
    };
    Reader::new()
        .read_raw(bytes.to_vec())
        .map(|exif| summary(&exif))
        .unwrap_or_default()
}

fn summary(exif: &exif::Exif) -> Summary {
    let mut summary = Vec::new();
    for (field, tag) in [
        (Field::Make, Tag::Make),
        (Field::Camera, Tag::Model),
        (Field::Lens, Tag::LensModel),
        (Field::Taken, Tag::DateTimeOriginal),
        (Field::Exposure, Tag::ExposureTime),
        (Field::Aperture, Tag::FNumber),
        (Field::Iso, Tag::PhotographicSensitivity),
        (Field::FocalLength, Tag::FocalLength),
        (Field::Orientation, Tag::Orientation),
    ] {
        let Some(entry) = exif.get_field(tag, In::PRIMARY) else {
            continue;
        };
        let text = match &entry.value {
            Value::Ascii(parts) => {
                let Some(first) = parts.first() else { continue };
                String::from_utf8_lossy(&first[..first.len().min(256)]).into_owned()
            }
            _ if field == Field::Orientation => match entry.value.get_uint(0) {
                Some(n @ 1..=8) => n.to_string(),
                _ => continue,
            },
            _ if matches!(
                field,
                Field::Make | Field::Camera | Field::Lens | Field::Taken
            ) =>
            {
                continue;
            }
            Value::Rational(values) if values.len() == 1 => {
                entry.display_value().with_unit(exif).to_string()
            }
            _ if field == Field::Iso => match entry.value.get_uint(0) {
                Some(n) => n.to_string(),
                None => continue,
            },
            _ => continue,
        };
        let text: String = text
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(96)
            .collect();
        if !text.is_empty() {
            summary.push((field, text));
        }
    }
    summary
}
