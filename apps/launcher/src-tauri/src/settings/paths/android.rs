use std::path::PathBuf;

use super::super::folders::game_folder_in;
use crate::android::files_dir;

const CONFIG_FOLDER: &str = "config";

pub fn config_dir() -> Option<PathBuf> {
    files_dir().map(|f| f.join(CONFIG_FOLDER))
}

// The launcher and the game are one app: the data folder is the game's own `files/`.
pub fn default_data_folder() -> PathBuf {
    files_dir().unwrap_or_else(|| game_folder_in(None))
}

pub fn game_data_folder() -> PathBuf {
    files_dir().unwrap_or_default()
}
