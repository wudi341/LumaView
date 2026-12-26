//! Small local preference file, atomically replaced. Image contents,
//! thumbnails and EXIF data are never written here.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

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
        self.shortcuts
            .retain(|key, value| key.len() < 64 && !value.is_empty() && value.len() < 96);
        self.window = self
            .window
            .filter(|b| (380..=32768).contains(&b.width) && (320..=32768).contains(&b.height));
    }

    pub fn load(path: &Path) -> Result<Self> {
        let file = match File::open(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        let mut text = String::new();
        file.take(256 * 1024 + 1).read_to_string(&mut text)?;
        ensure!(text.len() <= 256 * 1024, "Settings file exceeds 256 KiB");
        let mut config: Self = toml::from_str(&text).context("Invalid settings")?;
        config.normalize();
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let parent = path.parent().context("Missing settings directory")?;
        fs::create_dir_all(parent)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(toml::to_string_pretty(self)?.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_is_mru_private_and_optional() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut config = Settings::default();
        for i in 1..=25 {
            config.remember(&dir.path().join(format!("第{i}.png")));
        }
        config.remember(&dir.path().join("第21.png"));
        assert_eq!(config.recent.len(), Settings::RECENT_COUNT);
        assert_eq!(config.recent[0], dir.path().join("第21.png"));
        let path = dir.path().join("settings.toml");
        config.save(&path)?;
        assert_eq!(config, Settings::load(&path)?);
        config.history = false;
        config.normalize();
        config.remember(&dir.path().join("never.png"));
        config.save(&path)?;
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
