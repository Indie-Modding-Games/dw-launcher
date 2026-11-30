use std::path::PathBuf;

use super::super::folders::{default_data_folder_for, game_folder_in};

pub fn config_dir() -> Option<PathBuf> {
    dirs::config_dir()
}

pub fn default_data_folder() -> PathBuf {
    default_data_folder_for(cfg!(windows), dirs::data_dir(), dirs::data_local_dir())
}

pub fn game_data_folder() -> PathBuf {
    game_folder_in(dirs::data_dir())
}
