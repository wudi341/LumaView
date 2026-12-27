//! Small local preference file, atomically replaced. Image contents,
//! thumbnails and EXIF data are never written here.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, TryLockError},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

const MAX_SETTINGS: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    English,
    Chinese,
}

impl Language {
    pub fn chinese(self) -> bool {
        static ZH: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
            sys_locale::get_locale().is_some_and(|locale| {
                locale
                    .split(['-', '_'])
                    .next()
                    .is_some_and(|tag| tag.eq_ignore_ascii_case("zh"))
            })
        });
        match self {
            Self::System => *ZH,
            Self::Chinese => true,
            Self::English => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartSize {
    #[default]
    Auto,
    Fit,
    Original,
}

impl From<StartSize> for crate::geometry::Zoom {
    fn from(size: StartSize) -> Self {
        match size {
            StartSize::Auto => Self::Auto,
            StartSize::Fit => Self::Fit,
            StartSize::Original => Self::Scale(1.),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub maximized: bool,
    /// Last observed physical pixels per thousand logical pixels. Older
    /// settings have no measurement and use zero.
    #[serde(default)]
    pub scale_milli: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub language: Language,
    pub start_size: StartSize,
    pub wrap: bool,
    pub checker: bool,
    pub history: bool,
    pub restore_window: bool,
    pub prefetch: bool,
    pub slideshow_secs: u32,
    pub cache_mib: u32,
    pub window: Option<Geometry>,
    pub recent: Vec<PathBuf>,
    pub shortcuts: BTreeMap<String, String>,
}

pub const DEFAULT_CACHE_MIB: u32 = 64;

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            language: Language::System,
            start_size: StartSize::Auto,
            wrap: true,
            checker: false,
            history: true,
            restore_window: true,
            prefetch: true,
            slideshow_secs: 5,
            cache_mib: DEFAULT_CACHE_MIB,
            window: None,
            recent: Vec::new(),
            shortcuts: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub const RECENT_COUNT: usize = 12;

    pub fn file() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("LumaView").join("settings.toml"))
    }

    pub fn remember(&mut self, path: &Path) {
        if !self.history || !path.is_absolute() || path.to_str().is_none() {
            return;
        }
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(Self::RECENT_COUNT);
    }

    pub fn normalize(&mut self) {
        self.cache_mib = self.cache_mib.clamp(32, 1024);
        self.slideshow_secs = self.slideshow_secs.clamp(1, 3600);
        if !self.history {
            self.recent.clear();
        }
        self.recent.retain(|p| p.is_absolute());
        self.recent.truncate(Self::RECENT_COUNT);
        self.shortcuts.retain(|key, value| {
            key.len() < 64
                && !value.is_empty()
                && value.len() < 96
                && value != "escape"
                && !crate::command::reserved(value, cfg!(target_os = "macos"))
        });
        self.window = self
            .window
            .filter(|b| (380..=32768).contains(&b.width) && (320..=32768).contains(&b.height));
    }

    fn read_text(path: &Path) -> Result<String> {
        match fs::metadata(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
            result => ensure!(result?.is_file(), "Expected a settings file"),
        }
        let file = File::open(path)?;
        ensure!(file.metadata()?.is_file(), "Expected a settings file");
        let mut text = String::new();
        file.take(MAX_SETTINGS as u64 + 1)
            .read_to_string(&mut text)?;
        ensure!(text.len() <= MAX_SETTINGS, "Settings file exceeds 256 KiB");
        Ok(text)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut config: Self =
            toml::from_str(&Self::read_text(path)?).context("Invalid settings")?;
        config.normalize();
        Ok(config)
    }
}

/// Accumulate edits from one process. Never copy an old snapshot's entire
/// history over another process's more recent clear or privacy preference.
pub struct Edits {
    before: Arc<Settings>,
    after: Arc<Settings>,
    forget: bool,
    opened: Vec<PathBuf>,
}

impl Edits {
    pub fn new(before: Arc<Settings>) -> Self {
        Self {
            after: before.clone(),
            before,
            forget: false,
            opened: Vec::new(),
        }
    }

    pub fn record(&mut self, next: Arc<Settings>) {
        // The UI modifies recents by clearing or remembering one path at a time.
        if (!next.history && self.after.history)
            || (next.recent.is_empty() && !self.after.recent.is_empty())
        {
            self.forget = true;
            self.opened.clear();
        } else if next.recent != self.after.recent
            && let Some(path) = next.recent.first()
        {
            self.opened.retain(|p| p != path);
            self.opened.insert(0, path.clone());
            self.opened.truncate(Settings::RECENT_COUNT);
        }
        self.after = next;
    }

    fn merge(&self, mut current: Settings) -> Settings {
        current.normalize();
        let (before, after) = (&self.before, &self.after);
        macro_rules! apply {
            ($($field:ident),+) => {
                $(if before.$field != after.$field {
                    current.$field = after.$field;
                })+
            };
        }
        apply!(
            theme,
            language,
            start_size,
            wrap,
            checker,
            history,
            restore_window,
            prefetch,
            slideshow_secs,
            cache_mib,
            window
        );
        if before.shortcuts != after.shortcuts {
            current.shortcuts.retain(|k, _| {
                !before.shortcuts.contains_key(k) || after.shortcuts.contains_key(k)
            });
            for (key, binding) in &after.shortcuts {
                if before.shortcuts.get(key) != Some(binding) {
                    current.shortcuts.insert(key.clone(), binding.clone());
                }
            }
        }
        if self.forget {
            current.recent.clear();
        }
        for path in self.opened.iter().rev() {
            current.remember(path);
        }
        current.normalize();
        current
    }

    pub fn save(&self, path: &Path) -> Result<Settings> {
        let parent = path.parent().context("Missing settings directory")?;
        fs::create_dir_all(parent)?;
        // Lock a separate stable file because persisting the TOML replaces
        // its inode. One slow sync can take hundreds of milliseconds.
        // Back off while another process persists, with a bound at exit.
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(parent.join("settings.lock"))?;
        let start = Instant::now();
        let mut retry = Duration::from_millis(4);
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if start.elapsed() < Duration::from_secs(3) => {
                    std::thread::sleep(retry);
                    retry = (retry * 2).min(Duration::from_millis(64));
                }
                Err(error) => return Err(error.into()),
            }
        }
        let mut table = Settings::read_text(path)?.parse::<toml::Table>()?;
        let merged = self.merge(table.clone().try_into()?);
        // Preserve unknown root keys from newer versions of the application.
        if merged.window.is_none() {
            table.remove("window");
        }
        table.extend(toml::Table::try_from(&merged)?);
        let text = toml::to_string_pretty(&table)?;
        ensure!(text.len() <= MAX_SETTINGS, "Settings file exceeds 256 KiB");
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(text.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(path)?;
        Ok(merged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_window_files_load_without_a_scale_and_round_trip_fractional_dpi() -> Result<()> {
        let mut g: Geometry = toml::from_str("x=-200\ny=120\nwidth=900\nheight=700")?;
        assert_eq!(g.scale_milli, 0);
        g.scale_milli = 1750;
        assert_eq!(g, toml::from_str(&toml::to_string(&g)?)?);
        Ok(())
    }

    #[test]
    fn another_process_can_disable_history_without_old_paths_returning() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let mut local = Settings::default();
        local.remember(&dir.path().join("old.jpg"));
        let mut edits = Edits::new(Arc::new(local.clone()));
        local.remember(&dir.path().join("private.jpg"));
        local.checker = true;
        edits.record(Arc::new(local));
        fs::write(&path, "history=false\ntheme='dark'\n[future]\nkey=23\n")?;
        let merged = edits.save(&path)?;
        assert!(merged.checker && !merged.history && merged.recent.is_empty());
        assert_eq!(merged.theme, Theme::Dark);
        let text = fs::read_to_string(&path)?;
        assert!(!text.contains(".jpg"));
        assert_eq!(
            text.parse::<toml::Table>()?["future"]["key"].as_integer(),
            Some(23)
        );
        assert_eq!(merged, Settings::load(&path)?);
        Ok(())
    }

    #[test]
    fn only_newly_opened_paths_survive_an_external_clear() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let mut local = Settings::default();
        local.remember(&dir.path().join("forgotten.jpg"));
        let mut edits = Edits::new(Arc::new(local.clone()));
        let other = dir.path().join("other.jpg");
        let this = dir.path().join("local.jpg");
        let mut sibling = Edits::new(Arc::new(local.clone()));
        local.recent.clear();
        sibling.record(Arc::new(local.clone()));
        local.remember(&other);
        sibling.record(Arc::new(local));
        sibling.save(&path)?;
        let mut old = (*edits.before).clone();
        old.remember(&this);
        edits.record(Arc::new(old));
        assert_eq!(edits.save(&path)?.recent, [this, other]);
        Ok(())
    }

    #[test]
    fn retry_preserves_changes_across_a_slow_sync() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let lock = File::create(dir.path().join("settings.lock"))?;
        lock.try_lock()?;
        let mut edits = Edits::new(Arc::new(Settings::default()));
        edits.record(Arc::new(Settings {
            checker: true,
            ..Default::default()
        }));
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let gate = barrier.clone();
        let dest = path.clone();
        let worker = std::thread::spawn(move || {
            gate.wait();
            edits.save(&dest)
        });
        barrier.wait();
        std::thread::sleep(Duration::from_millis(500));
        fs::write(&path, "theme='dark'\nhistory=false\n")?;
        drop(lock);
        let result = worker
            .join()
            .map_err(|_| anyhow::anyhow!("Settings worker failed"))??;
        assert!(result.checker && !result.history);
        assert_eq!(result.theme, Theme::Dark);
        assert_eq!(result, Settings::load(&path)?);
        Ok(())
    }

    #[test]
    fn independent_writers_serialize_atomic_updates() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let barrier = Arc::new(std::sync::Barrier::new(4));
        let mut writers = Vec::new();
        for id in 0..4 {
            let mut settings = Settings::default();
            let mut edits = Edits::new(Arc::new(settings.clone()));
            settings.remember(&dir.path().join(format!("photo{id}.png")));
            edits.record(Arc::new(settings));
            let path = path.clone();
            let barrier = barrier.clone();
            writers.push(std::thread::spawn(move || {
                barrier.wait();
                edits.save(&path)
            }));
        }
        for writer in writers {
            writer
                .join()
                .map_err(|_| anyhow::anyhow!("Writer failed"))??;
        }
        let saved = Settings::load(&path)?;
        assert_eq!(saved.recent.len(), 4);
        for id in 0..4 {
            assert!(
                saved
                    .recent
                    .contains(&dir.path().join(format!("photo{id}.png")))
            );
        }
        Ok(())
    }

    #[test]
    fn invalid_external_edits_and_excessive_output_are_not_overwritten() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let edits = Edits::new(Arc::new(Settings::default()));
        for text in [
            "??".into(),
            "cache_mib='no'".into(),
            format!("extra='{}'", "x".repeat(MAX_SETTINGS - 20)),
        ] {
            fs::write(&path, &text)?;
            assert!(edits.save(&path).is_err());
            assert_eq!(fs::read_to_string(&path)?, text);
        }
        Ok(())
    }
    #[test]
    fn history_is_mru_private_and_optional() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut config = Settings::default();
        let mut changes = Edits::new(Arc::new(config.clone()));
        for i in 1..=25 {
            config.remember(&dir.path().join(format!("第{i}.png")));
            changes.record(Arc::new(config.clone()));
        }
        config.remember(&dir.path().join("第21.png"));
        changes.record(Arc::new(config.clone()));
        assert_eq!(config.recent.len(), Settings::RECENT_COUNT);
        assert_eq!(config.recent[0], dir.path().join("第21.png"));
        let path = dir.path().join("settings.toml");
        changes.save(&path)?;
        assert_eq!(config, Settings::load(&path)?);
        let mut changes = Edits::new(Arc::new(config.clone()));
        config.history = false;
        config.normalize();
        config.remember(&dir.path().join("never.png"));
        changes.record(Arc::new(config));
        changes.save(&path)?;
        assert!(Settings::load(&path)?.recent.is_empty());
        Ok(())
    }
    #[test]
    fn partial_invalid_and_future_preferences() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        fs::write(&path, "cache_mib=99999\nslideshow_secs=0\nunknown_key=42")?;
        let config = Settings::load(&path)?;
        assert_eq!(config.cache_mib, 1024);
        assert_eq!(config.slideshow_secs, 1);
        assert!(config.wrap);
        fs::write(&path, "???")?;
        assert!(Settings::load(&path).is_err());
        assert_eq!(fs::read_to_string(path)?, "???");
        Ok(())
    }
}
