use std::path::Path;

use tauri::{AppHandle, Builder, Wry};

use super::types::{Installed, PlayCheck};
use crate::commands::types::{PacksInfo, PhoneGraphics, UpdateInfo};
use crate::failure::{code, Failure, Feature, Result};
use crate::reports::Report;
use crate::settings::Settings;
use crate::system_check::GraphicsCheck;
use crate::AppState;

pub trait Install {
    fn installed(&self, app: &AppHandle, data: &Path) -> Installed;
    /// The version of the game that will play, for content made for a newer one.
    fn game_version(&self, app: &AppHandle, data: &Path) -> Option<String>;
    fn has_previous(&self, app: &AppHandle, settings: &Settings) -> bool;
    fn game_available(&self) -> bool;
    async fn install_disc(&self, app: &AppHandle, state: &AppState, path: String) -> Result<()>;
    async fn reextract(&self, app: &AppHandle, state: &AppState, path: Option<String>) -> Result<()>;
    fn delete_content(&self, app: &AppHandle, data: &Path) -> Result<()>;

    async fn install_documents(&self, _app: &AppHandle, _state: &AppState, _uris: Vec<String>) -> Result<()> {
        Err(Failure::new(code::UNSUPPORTED_FORMAT, ""))
    }
}

pub trait Play {
    const PLAY_CHECKS: &'static [PlayCheck];

    fn has_game(&self, data: &Path) -> bool;
    fn content_missing(&self, app: &AppHandle, data: &Path) -> Option<Failure>;
    /// `picks`: the game's arguments that pick which game it starts (games::start_args).
    async fn play(&self, app: &AppHandle, state: &AppState, picks: &[String]) -> Result<()>;
    async fn graphics(&self, app: &AppHandle, state: &AppState, again: bool) -> (Option<GraphicsCheck>, Option<PhoneGraphics>);
}

pub trait AutoStart {
    fn content_ready(&self, _app: &AppHandle) -> bool {
        false
    }

    fn opened_by_game(&self, _app: &AppHandle) -> bool {
        false
    }
}

// The game package's own programs, the file manager and the launcher's installer: on Android the game is a second
// Activity of the same app (apps/docs/architecture/android-launcher-bridge.md).
pub trait GamePackage {
    fn require_game_package(&self) -> Result<()> {
        Err(Failure::unsupported(Feature::GamePackage))
    }

    async fn convert_content(&self, _app: &AppHandle, _state: &AppState) -> Result<()> {
        Err(Failure::unsupported(Feature::GamePackage))
    }

    async fn check_updates(&self, _app: &AppHandle, _state: &AppState, _record: bool) -> Result<UpdateInfo> {
        Err(Failure::unsupported(Feature::GamePackage))
    }

    async fn update_game(&self, _app: &AppHandle, _state: &AppState) -> Result<()> {
        Err(Failure::unsupported(Feature::GamePackage))
    }

    async fn rollback_game(&self, _app: &AppHandle, _state: &AppState) -> Result<()> {
        Err(Failure::unsupported(Feature::GamePackage))
    }
}

// A phone's package is replaced by the system's installer.
pub trait LauncherUpdate {
    async fn download_launcher(&self, _app: &AppHandle, _state: &AppState) -> Result<String> {
        Err(Failure::unsupported(Feature::LauncherUpdate))
    }

    fn install_pending_launcher(&self, _state: &AppState) {}
}

// Desktop packs come with the game package.
pub trait TeamPacks {
    async fn check_packs(&self, _app: &AppHandle, _state: &AppState) -> Result<PacksInfo> {
        Err(Failure::unsupported(Feature::TeamPacks))
    }

    async fn update_packs(&self, _app: &AppHandle, _state: &AppState) -> Result<()> {
        Err(Failure::unsupported(Feature::TeamPacks))
    }

    async fn rollback_packs(&self, _app: &AppHandle, _state: &AppState) -> Result<()> {
        Err(Failure::unsupported(Feature::TeamPacks))
    }
}

pub trait PhoneGraphicsPreset {
    fn set_graphics_mode(&self, _app: &AppHandle, _state: &AppState, _mode: String) -> Result<Option<PhoneGraphics>> {
        Err(Failure::unsupported(Feature::PhoneGraphics))
    }

    fn mirror_launcher_options(&self, _state: &AppState) {}
}

// Android has no folder to open: reports and logs go through the system's share sheet.
pub trait Sharing {
    async fn list_reports(&self) -> Result<Vec<Report>> {
        Err(Failure::unsupported(Feature::Reports))
    }

    async fn share_report(&self, _app: &AppHandle, _name: Option<String>, _title: Option<String>) -> Result<Report> {
        Err(Failure::unsupported(Feature::Reports))
    }

    async fn share_logs(&self, _app: &AppHandle, _state: &AppState, _title: Option<String>) -> Result<()> {
        Err(Failure::unsupported(Feature::Logs))
    }
}

pub trait Startup {
    fn plugins(&self, builder: Builder<Wry>) -> Builder<Wry>;
    fn setup(&self, app: &AppHandle);
}
