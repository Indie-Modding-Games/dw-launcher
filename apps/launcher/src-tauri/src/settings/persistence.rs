use std::fs;
use std::path::{Path, PathBuf};

use super::constants::{API_BASE_ENV, FORGOTTEN_KEYS, LAUNCHER_FOLDER, ORGANIZATION_FOLDER, SETTINGS_FILE};
use super::language::is_language;
use super::paths::config_dir;
use super::Settings;
use crate::failure::Result;
use crate::store::write_atomically;

impl Settings {
    pub fn file() -> Option<PathBuf> {
        config_dir().map(|d| d.join(ORGANIZATION_FOLDER).join(LAUNCHER_FOLDER).join(SETTINGS_FILE))
    }

    pub fn load_from(path: &Path) -> Settings {
        let mut settings: Settings = fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if !is_language(&settings.language) {
            settings.language.clear();
        }
        settings.unknown.retain(|key, _| !FORGOTTEN_KEYS.contains(&key.as_str()));
        settings
    }

    pub fn load() -> Settings {
        let mut settings = Self::file().map(|f| Self::load_from(&f)).unwrap_or_default();
        if let Ok(api) = std::env::var(API_BASE_ENV) {
            if !api.is_empty() {
                settings.api_base = api;
            }
        }
        settings
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let text = serde_json::to_vec_pretty(self).expect("settings serialize");
        write_atomically(path, &text)
    }

    pub fn save(&self) -> Result<()> {
        match Self::file() {
            Some(file) => self.save_to(&file),
            None => Ok(()),
        }
    }
}
