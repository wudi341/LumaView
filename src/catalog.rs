//! Flat, deterministic directory navigation. No image decoding or metadata
//! probes are needed for ordinary directory entries.
use std::{
    cmp::Ordering,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

fn jpeg_suffix(extension: &OsStr) -> bool {
    ["jpg", "jpeg", "jfif", "jpe"]
        .iter()
        .any(|s| extension.eq_ignore_ascii_case(s))
}

pub fn jpeg_path(path: &Path) -> bool {
    path.extension().is_some_and(jpeg_suffix)
}

/// Test the suffix without allocating a lowercase copy for each entry.
/// Actual decoding always checks the contents, including for renamed files.
pub fn is_candidate(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        jpeg_suffix(ext)
            || (cfg!(feature = "heic")
                && (ext.eq_ignore_ascii_case("heic") || ext.eq_ignore_ascii_case("heif")))
            || [
                "png", "webp", "gif", "tif", "tiff", "bmp", "ico", "avif", "svg", "apng",
            ]
            .iter()
            .any(|s| ext.eq_ignore_ascii_case(s))
    })
}

/// Compare arbitrarily long decimal runs without parsing or allocating.
/// The byte-wise tie break makes case-insensitive comparisons deterministic
/// on case-sensitive volumes and keeps non-UTF-8 names distinct.
pub fn natural_cmp(a: &Path, b: &Path) -> Ordering {
    fn bytes(p: &Path) -> &[u8] {
        p.file_name().unwrap_or_default().as_encoded_bytes()
    }
    let (left, right) = (bytes(a), bytes(b));
    let (mut x, mut y) = (left, right);
    let mut padding = Ordering::Equal;
    while let (Some(&i), Some(&j)) = (x.first(), y.first()) {
        if i.is_ascii_digit() && j.is_ascii_digit() {
            let (nx, rest_x) = number(x);
            let (ny, rest_y) = number(y);
            let order = nx.len().cmp(&ny.len()).then_with(|| nx.cmp(ny));
            if order != Ordering::Equal {
                return order;
            }
            padding = padding.then_with(|| (x.len() - rest_x.len()).cmp(&(y.len() - rest_y.len())));
            (x, y) = (rest_x, rest_y);
        } else {
            let order = i.to_ascii_lowercase().cmp(&j.to_ascii_lowercase());
            if order != Ordering::Equal {
                return order;
            }
            (x, y) = (&x[1..], &y[1..]);
        }
    }
    x.len()
        .cmp(&y.len())
        .then(padding)
        .then_with(|| left.cmp(right))
}

fn number(bytes: &[u8]) -> (&[u8], &[u8]) {
    let len = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    let digits = &bytes[..len];
    let zeros = digits.iter().take_while(|&&b| b == b'0').count();
    (&digits[zeros..], &bytes[len..])
}

#[derive(Default, Debug)]
pub struct Catalog {
    files: Vec<PathBuf>,
    index: usize,
    // A recently opened path can disappear before the folder scan. Keep
    // its insertion point for navigation without adding a phantom entry.
    missing: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug)]
pub enum Step {
    First,
    Previous,
    Next,
    Last,
}

impl Catalog {
    /// Called on a worker. Returning false from progress stops an obsolete scan.
    pub fn scan(
        dir: &Path,
        selected: Option<&Path>,
        mut progress: impl FnMut(usize) -> bool,
    ) -> io::Result<Self> {
        let mut files = Vec::new();
        for (i, entry) in fs::read_dir(dir)?.enumerate() {
            if i % 512 == 0 && !progress(files.len()) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            if !is_candidate(&path) && Some(path.as_path()) != selected {
                continue;
            }
            if entry
                .file_type()
                .is_ok_and(|ty| ty.is_file() || (ty.is_symlink() && path.is_file()))
            {
                files.push(path);
            }
        }
        files.sort_unstable_by(|a, b| natural_cmp(a, b));
        let mut catalog = Self {
            files,
            ..Default::default()
        };
        if let Some(path) = selected {
            catalog.locate(path);
            // Directory enumeration may return different case or Unicode
            // normalization on a case-insensitive volume. Only resolve an
            // alias that actually exists. Never select a different Linux file.
            if catalog.missing.is_some()
                && path.is_file()
                && let Ok(canonical) = fs::canonicalize(path)
                && let Ok(index) = catalog
                    .files
                    .binary_search_by(|p| natural_cmp(p, &canonical))
            {
                catalog.index = index;
                catalog.missing = None;
            }
        }
        Ok(catalog)
    }

    pub fn locate(&mut self, path: &Path) {
        match self.files.binary_search_by(|p| natural_cmp(p, path)) {
            Ok(index) => {
                self.index = index;
                self.missing = None;
            }
            Err(index) => {
                self.index = index;
                self.missing = Some(path.to_owned());
            }
        }
    }

    pub fn is_missing(&self) -> bool {
        self.missing.is_some()
    }

    /// Keep the same selection when files move around it. If the selected
    /// file disappeared, fall forward to its natural successor or the last item.
    pub fn nearest(&mut self, path: &Path) {
        let pos = self
            .files
            .binary_search_by(|p| natural_cmp(p, path))
            .unwrap_or_else(|i| i);
        self.missing = None;
        self.index = pos.min(self.len().saturating_sub(1));
    }

    pub fn apply(&mut self, changes: impl IntoIterator<Item = (PathBuf, bool)>) {
        let selected = self.current().map(Path::to_owned);
        for (path, present) in changes {
            match (
                self.files.binary_search_by(|p| natural_cmp(p, &path)),
                present,
            ) {
                (Ok(i), false) => {
                    self.files.remove(i);
                }
                (Err(i), true) => self.files.insert(i, path),
                _ => {}
            }
        }
        if let Some(missing) = self.missing.take() {
            self.locate(&missing);
        } else if let Some(path) = selected {
            self.nearest(&path);
        }
    }

    /// A small moving window around the selection, shifted at either end.
    pub fn visible(&self, capacity: usize) -> std::ops::Range<usize> {
        let count = self.len().min(capacity);
        let start = self.index.saturating_sub(count / 2).min(self.len() - count);
        start..start + count
    }

    pub fn current(&self) -> Option<&Path> {
        if self.is_missing() {
            return None;
        }
        self.at(self.index)
    }
    pub fn at(&self, index: usize) -> Option<&Path> {
        self.files.get(index).map(PathBuf::as_path)
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn len(&self) -> usize {
        self.files.len()
    }
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn target(&self, step: Step, wrap: bool) -> Option<usize> {
        let last = self.len().checked_sub(1)?;
        let i = match step {
            Step::First => 0,
            Step::Last => last,
            Step::Previous if self.index > 0 => self.index - 1,
            Step::Next if self.is_missing() && self.index <= last => self.index,
            Step::Next if self.index < last => self.index + 1,
            Step::Previous if wrap => last,
            Step::Next if wrap => 0,
            _ => return None,
        };
        (self.is_missing() || i != self.index).then_some(i)
    }

    pub fn select(&mut self, index: usize) -> Option<PathBuf> {
        let path = self.files.get(index)?.clone();
        self.missing = None;
        self.index = index;
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiple_numeric_runs_case_unicode_and_unbounded_numbers() {
        let mut names = [
            "猫10.png",
            "猫2.png",
            "X02_3.jpg",
            "x2_3.jpg",
            "x2_10.jpg",
            "x2_000.jpg",
            "x111111111111111111111111.jpg",
            "x99999999999999999999999.jpg",
        ];
        names.sort_by(|a, b| natural_cmp(Path::new(a), Path::new(b)));
        assert_eq!(
            names,
            [
                "x2_000.jpg",
                "x2_3.jpg",
                "X02_3.jpg",
                "x2_10.jpg",
                "x99999999999999999999999.jpg",
                "x111111111111111111111111.jpg",
                "猫2.png",
                "猫10.png"
            ]
        );
    }

    #[test]
    fn visible_range_never_wraps_duplicates() {
        let mut list = Catalog::default();
        assert_eq!(list.visible(5), 0..0);
        list.files = (0..10000).map(|i| PathBuf::from(format!("{i}"))).collect();
        assert_eq!(list.visible(7), 0..7);
        list.select(501);
        assert_eq!(list.visible(7), 498..505);
        list.select(9999);
        assert_eq!(list.visible(7), 9993..10000);
        assert_eq!(list.visible(20000), 0..10000);
    }

    #[test]
    fn wrapping_and_edges() {
        let mut c = Catalog::default();
        assert_eq!(c.target(Step::First, true), None);
        c.files.push("1".into());
        assert_eq!(c.target(Step::Next, true), None);
        c.files.push("2".into());
        assert_eq!(c.target(Step::Previous, false), None);
        assert_eq!(c.target(Step::Previous, true), Some(1));
        c.select(1);
        assert_eq!(c.target(Step::Next, true), Some(0));
        assert_eq!(c.target(Step::Next, false), None);
        assert_eq!(c.select(99), None);
        assert_eq!(c.index(), 1);
    }
}
