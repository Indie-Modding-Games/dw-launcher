use std::path::{Path, PathBuf};

pub const CONTENT_FOLDER: &str = "content";
pub const PACKS_FOLDER: &str = "packs";
pub const SAVES_FOLDER: &str = "saves";
pub const REPORTS_FOLDER: &str = "reports";
pub const LOGS_FOLDER: &str = "logs";
pub const DOWNLOADS_FOLDER: &str = "downloads";
pub const TMP_FOLDER: &str = "tmp";
pub const DISC_FOLDER: &str = "disc";
pub const STAGE_FOLDER: &str = "stage";
pub const RETIRED_FOLDER: &str = "retired";
pub const OLD_BRIDGE_FOLDER: &str = "bridge";
pub const PREVIOUS_PACKS_FOLDER: &str = "packs.previous";
pub const PREVIOUS_PACKS_NEW_FOLDER: &str = "packs.previous.new";
pub const PREVIOUS_PACKS_OLD_FOLDER: &str = "packs.previous.old";
pub const PACKS_SWAP_FOLDER: &str = "packs.swap";
pub const JOURNAL_FILE: &str = ".journal";
pub const GAME_LOCK_FILE: &str = "game.running";
pub const GAME_SETTINGS_FILE: &str = "settings.yaml";
pub const GAME_SETTINGS_BACKUP_EXTENSION: &str = "yaml.launcher-backup";

pub fn unpacked_disc(data: &Path) -> PathBuf {
    data.join(TMP_FOLDER).join(DISC_FOLDER)
}

pub fn staged_packs(data: &Path) -> PathBuf {
    data.join(STAGE_FOLDER).join(PACKS_FOLDER)
}

pub fn game_settings(data: &Path) -> PathBuf {
    data.join(GAME_SETTINGS_FILE)
}
