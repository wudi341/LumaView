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
    time::{Duration, Instant, SystemTime},
};

const MAX_SETTINGS: usize = 256 * 1024;
// A reset applies across processes, including writers delayed by a busy
// disk. Only the reset boundary is persisted, never a timestamp per path.
const RECENT_RESET: &str = "recent_reset_us";

fn micros(time: SystemTime) -> i64 {
    let elapsed = time
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(elapsed.as_micros()).unwrap_or(i64::MAX)
}

fn reset_micros(table: &toml::Table) -> Result<Option<i64>> {
    table
        .get(RECENT_RESET)
        .map(|v| {
            v.as_integer()
                .filter(|v| *v >= 0)
                .context("Invalid recent history boundary")
        })
        .transpose()
}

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
        Self::load_with_reset(path).map(|(config, _)| config)
    }

    pub fn load_with_reset(path: &Path) -> Result<(Self, Option<SystemTime>)> {
        let table = Self::read_text(path)?
            .parse::<toml::Table>()
            .context("Invalid settings")?;
        let reset = reset_micros(&table)?
            .map(|value| {
                SystemTime::UNIX_EPOCH
                    .checked_add(Duration::from_micros(value as u64))
                    .context("Invalid recent history boundary")
            })
            .transpose()?;
        let mut config: Self = table.try_into().context("Invalid settings")?;
        config.normalize();
        Ok((config, reset))
    }
}

/// Accumulate edits from one process. Never copy an old snapshot's entire
/// history over another process's more recent clear or privacy preference.
pub struct Edits {
    before: Arc<Settings>,
    after: Arc<Settings>,
    reset: Option<i64>,
    cleared: bool,
    history_change: Option<i64>,
    opened: Vec<(PathBuf, i64)>,
}

impl Edits {
    pub fn new(before: Arc<Settings>) -> Self {
        Self {
            after: before.clone(),
            before,
            reset: None,
            cleared: false,
            history_change: None,
            opened: Vec::new(),
        }
    }

    pub fn record(&mut self, next: Arc<Settings>) {
        self.record_at(next, SystemTime::now());
    }

    /// Use the time of the UI action, even when the writer was blocked.
    pub fn record_at(&mut self, next: Arc<Settings>, edited: SystemTime) {
        let policy_changed = next.history != self.after.history;
        if policy_changed {
            self.history_change = Some(micros(edited));
        }
        // The UI modifies recents by clearing or remembering one path at a time.
        let cleared = next.recent.is_empty() && !self.after.recent.is_empty();
        if policy_changed || cleared {
            self.reset = self.reset.max(Some(micros(edited)));
            self.cleared |= cleared || !next.history;
            self.opened.clear();
        } else if next.recent != self.after.recent
            && let Some(path) = next.recent.first()
        {
            self.opened.retain(|(p, _)| p != path);
            self.opened.insert(0, (path.clone(), micros(edited)));
            self.opened.truncate(Settings::RECENT_COUNT);
        }
        self.after = next;
    }

    fn merge(&self, mut current: Settings, cutoff: Option<i64>) -> Settings {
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
        // Ties and clocks behind the saved reset favor privacy. An old opt-in
        // must not undo a later opt-out. Clearing and disabling always work.
        let now = micros(SystemTime::now());
        let newer = |at, boundary: Option<i64>| at <= now && boundary.is_none_or(|t| at > t);
        if !before.history && cutoff.is_none() {
            // A removed settings file has no evidence of a new opt-in.
            current.history = false;
        }
        if self
            .history_change
            .is_some_and(|at| !after.history || newer(at, cutoff))
        {
            current.history = after.history;
        }
        if self.cleared {
            current.recent.clear();
        }
        for (path, at) in self.opened.iter().rev() {
            if newer(*at, cutoff.max(self.reset)) {
                current.remember(path);
            }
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
        let cutoff = reset_micros(&table)?;
        let merged = self.merge(table.clone().try_into()?, cutoff);
        if let Some(reset) = self.reset.filter(|at| cutoff.is_none_or(|t| *at > t)) {
            table.insert(RECENT_RESET.into(), toml::Value::Integer(reset));
        }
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
        let cleared = SystemTime::UNIX_EPOCH + Duration::from_secs(123);
        sibling.record_at(Arc::new(local.clone()), cleared);
        local.remember(&other);
        sibling.record_at(Arc::new(local), cleared + Duration::from_secs(1));
        sibling.save(&path)?;
        let mut old = (*edits.before).clone();
        old.remember(&this);
        edits.record(Arc::new(old));
        assert_eq!(edits.save(&path)?.recent, [this, other]);
        Ok(())
    }

    #[test]
    fn a_delayed_batch_cannot_replay_paths_opened_before_an_external_clear() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let mut initial = Settings::default();
        initial.remember(&dir.path().join("prior.jpg"));
        fs::write(&path, toml::to_string(&initial)?)?;
        let mut delayed = Edits::new(Arc::new(initial.clone()));
        let mut newer = Edits::new(Arc::new(initial.clone()));

        let mut queued = initial.clone();
        queued.checker = true;
        queued.remember(&dir.path().join("in-flight.jpg"));
        delayed.record(Arc::new(queued.clone()));
        initial.recent.clear();
        newer.record(Arc::new(initial));
        assert!(newer.save(&path)?.recent.is_empty());

        let fresh = dir.path().join("new.jpg");
        queued.remember(&fresh);
        delayed.record(Arc::new(queued));
        let saved = delayed.save(&path)?;
        assert!(saved.checker);
        assert_eq!(saved.recent, [fresh]);
        assert!(!fs::read_to_string(&path)?.contains("in-flight"));
        Ok(())
    }

    #[test]
    fn opting_back_in_rejects_pending_paths_from_another_process() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let old = Arc::new(Settings::default());
        let mut queued = Edits::new(old.clone());
        let opened = SystemTime::UNIX_EPOCH + Duration::from_secs(42);
        let mut stale = (*old).clone();
        stale.remember(&dir.path().join("pending.jpg"));
        queued.record_at(Arc::new(stale), opened);

        let mut turn_off = Edits::new(old.clone());
        turn_off.record_at(
            Arc::new(Settings {
                history: false,
                ..Settings::default()
            }),
            opened + Duration::from_secs(1),
        );
        let disabled = turn_off.save(&path)?;
        assert!(!disabled.history);
        let mut turn_on = Edits::new(Arc::new(disabled));
        turn_on.record_at(old, opened + Duration::from_secs(2));
        assert!(turn_on.save(&path)?.history);
        let result = queued.save(&path)?;
        assert!(result.history && result.recent.is_empty());
        assert!(!fs::read_to_string(&path)?.contains("pending.jpg"));
        Ok(())
    }

    #[test]
    fn a_late_decode_or_writer_uses_the_request_time_even_on_retry() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let reset = SystemTime::UNIX_EPOCH + Duration::from_secs(9);
        let mut initial = Settings::default();
        initial.remember(&dir.path().join("earlier.jpg"));
        let mut clear = Edits::new(Arc::new(initial.clone()));
        clear.record_at(Arc::new(Settings::default()), reset);
        clear.save(&path)?;
        let saved = fs::read_to_string(&path)?;
        assert_eq!(
            saved.parse::<toml::Table>()?[RECENT_RESET].as_integer(),
            Some(9_000_000)
        );

        let mut queue = Edits::new(Arc::new(initial.clone()));
        for (name, relative_us) in [("late", 1), ("tie", 0)] {
            initial.remember(&dir.path().join(name));
            queue.record_at(
                Arc::new(initial.clone()),
                reset - Duration::from_micros(relative_us),
            );
        }
        fs::write(&path, "bad = [")?;
        assert!(queue.save(&path).is_err());
        fs::write(&path, saved)?;
        let new = dir.path().join("safe.jpg");
        initial.remember(&new);
        queue.record_at(Arc::new(initial), reset + Duration::from_micros(1));
        assert_eq!(queue.save(&path)?.recent, [new]);
        let mut table = fs::read_to_string(&path)?.parse::<toml::Table>()?;
        assert_eq!(
            table.remove(RECENT_RESET).and_then(|v| v.as_integer()),
            Some(9_000_000)
        );
        assert_eq!(table, toml::Table::try_from(Settings::load(&path)?)?);
        Ok(())
    }

    #[test]
    fn a_stale_opt_in_cannot_override_an_opt_out_or_a_clock_rollback() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let disabled = Arc::new(Settings {
            history: false,
            ..Settings::default()
        });
        let mut enable = Edits::new(disabled.clone());
        enable.record_at(Arc::new(Settings::default()), at);
        let mut old = Settings::default();
        old.remember(&dir.path().join("private.jpg"));
        fs::write(
            &path,
            format!("recent_reset_us = 120000000\n{}", toml::to_string(&old)?),
        )?;
        let mut clear = Edits::new(Arc::new(old.clone()));
        clear.record_at(Arc::new(Settings::default()), at);
        assert!(clear.save(&path)?.recent.is_empty());
        let mut disable = Edits::new(Arc::new(old));
        disable.record_at(disabled.clone(), at);
        assert_eq!(disable.save(&path)?, *disabled);
        assert_eq!(enable.save(&path)?, *disabled);
        let table = fs::read_to_string(path)?.parse::<toml::Table>()?;
        assert_eq!(table[RECENT_RESET].as_integer(), Some(120_000_000));
        Ok(())
    }

    #[test]
    fn losing_the_settings_file_does_not_enable_history_on_the_next_edit() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("settings.toml");
        let disabled = Arc::new(Settings {
            history: false,
            ..Settings::default()
        });
        let mut edits = Edits::new(disabled.clone());
        edits.record(Arc::new(Settings {
            checker: true,
            ..(*disabled).clone()
        }));
        let result = edits.save(&path)?;
        assert!(result.checker && !result.history);
        let mut enable = Edits::new(Arc::new(result));
        enable.record(Arc::new(Settings::default()));
        assert!(enable.save(&path)?.history);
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
            "recent_reset_us=-1".into(),
            "recent_reset_us='invalid'".into(),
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
        assert!(!fs::read_to_string(&path)?.contains(RECENT_RESET));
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
