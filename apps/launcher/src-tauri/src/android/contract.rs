pub const GAME_PACKAGE: &str = "org.indiemoddinggames.dwe";
pub const GAME_PROCESS_SUFFIX: &str = ":game";
pub const PLUGIN_NAME: &str = "game";
pub const PLUGIN_CLASS: &str = "GamePlugin";

pub const FILES_ENV: &str = "DWE_ANDROID_FILES";
pub const LIBS_ENV: &str = "DWE_ANDROID_LIBS";
pub const CACHE_ENV: &str = "DWE_ANDROID_CACHE";
pub const GAME_ENV: &str = "DWE_ANDROID_GAME";
pub const GAME_AVAILABLE: &str = "1";

pub const SHARE_FOLDER: &str = "reports";

pub mod command {
    pub const GAME_INFO: &str = "gameInfo";
    pub const LAUNCH_GAME: &str = "launchGame";
    pub const ENVIRONMENT: &str = "environment";
    pub const PICKED_OPEN: &str = "pickedOpen";
    pub const SHARE_FILE: &str = "shareFile";
    pub const VULKAN: &str = "vulkan";
    pub const GPU_INFO: &str = "gpuInfo";
    pub const OPENED_BY_GAME: &str = "openedByGame";

    pub const ALL: [&str; 8] = [GAME_INFO, LAUNCH_GAME, ENVIRONMENT, PICKED_OPEN, SHARE_FILE, VULKAN, GPU_INFO, OPENED_BY_GAME];
}
