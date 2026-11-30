use super::Capabilities;

pub const ANDROID_OS: &str = "android";
pub const PLATFORM_KEY_SEPARATOR: char = '-';

pub const DESKTOP: Capabilities = Capabilities {
    drag_drop_disc: true,
    disc_from_documents: false,
    launcher_self_replace: true,
    game_package_update: true,
    team_packs: false,
    desktop_requirements: true,
    data_folder_change: true,
    open_logs_folder: true,
    custom_images: true,
};

pub const ANDROID: Capabilities = Capabilities {
    drag_drop_disc: false,
    disc_from_documents: true,
    launcher_self_replace: false,
    game_package_update: false,
    team_packs: true,
    desktop_requirements: false,
    data_folder_change: false,
    open_logs_folder: false,
    custom_images: false,
};
