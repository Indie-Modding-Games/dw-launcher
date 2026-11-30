use std::path::PathBuf;

use super::constants::{FALLBACK_BASE_FOLDER, GAME_FOLDER, ORGANIZATION_FOLDER};
use super::paths;
use super::Settings;

pub use paths::{default_data_folder, game_data_folder};

impl Settings {
    pub fn data_folder(&self) -> PathBuf {
        self.data_folder.clone().unwrap_or_else(default_data_folder)
    }

    pub fn uses_default_data_folder(&self) -> bool {
        self.data_folder.as_ref().is_none_or(|f| *f == default_data_folder())
    }
}

// Windows keeps the data in the local application data folder: hundreds of megabytes must not go to the roaming profile.
pub fn default_data_folder_for(windows: bool, data: Option<PathBuf>, local: Option<PathBuf>) -> PathBuf {
    let base = if windows { local.or(data) } else { data };
    game_folder_in(base)
}

pub(super) fn game_folder_in(base: Option<PathBuf>) -> PathBuf {
    base.unwrap_or_else(|| PathBuf::from(FALLBACK_BASE_FOLDER)).join(ORGANIZATION_FOLDER).join(GAME_FOLDER)
}
