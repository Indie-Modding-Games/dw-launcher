// A development build without DWE_LAUNCHER_GATEWAY points at a name that never resolves (.invalid), so it never
// talks to a real server.
pub const DEFAULT_API_BASE: &str = match option_env!("DWE_LAUNCHER_GATEWAY") {
    Some(url) if !url.is_empty() => url,
    _ => PLACEHOLDER_GATEWAY,
};
pub const PLACEHOLDER_GATEWAY: &str = "https://beta-gateway.invalid";
pub const DEFAULT_REPOSITORY: &str = "Indie-Modding-Games/dw-engine";
pub const API_BASE_ENV: &str = "DWE_LAUNCHER_API";
pub const LANGUAGES: [&str; 29] = [
    "en", "es", "pt", "pt_pt", "fr", "de", "it", "ca", "nl", "pl", "tr", "ru", "uk", "zh", "zh_hant", "ko", "ja",
    "vi", "id", "ms", "fil", "sv", "da", "nb", "fi", "el", "sr", "th", "ar",
];
pub const FALLBACK_LANGUAGE: &str = "en";

pub(super) const MAX_EXTRA_ARGS: usize = 32;
pub(super) const MAX_EXTRA_ENV: usize = 32;
pub(super) const MAX_ARG_BYTES: usize = 256;
pub(super) const MAX_VALUE_BYTES: usize = 2048;

pub(super) const ORGANIZATION_FOLDER: &str = "indie-modding-games";
pub(super) const GAME_FOLDER: &str = "dwe";
pub(super) const LAUNCHER_FOLDER: &str = "dwe-launcher";
pub(super) const SETTINGS_FILE: &str = "settings.json";
pub(super) const FALLBACK_BASE_FOLDER: &str = ".";
/// Keys of older launchers that a saved file no longer keeps.
pub(super) const FORGOTTEN_KEYS: [&str; 2] = ["api_base", "update_channel"];
