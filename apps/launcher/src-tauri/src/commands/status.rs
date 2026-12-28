use std::path::Path;

use base64::Engine;
use tauri::{AppHandle, State};

use super::game_interface;
use super::types::{Formats, Status};
use crate::appearance::{Appearance, ShownAppearance, WallpaperStore};
use crate::auto_update;
use crate::capabilities::capabilities_for;
use crate::content;
use crate::crash;
use crate::disc;
use crate::games;
use crate::links;
use crate::manifest;
use crate::platform::{self, Install};
use crate::state::public_key;
use crate::AppState;

// The map backgrounds stay PNG in base.pak; the title is a KTX2 texture there, so only a loose base pack offers it.
const BACKGROUNDS: [&str; 3] = ["map/gias05/background_day.png", "map/mayo06/background_day.png", "texture/etcna/title2.png"];
const PNG_DATA_URL: &str = "data:image/png;base64,";

pub fn launcher_version(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

fn shown_appearance(appearance: &Appearance) -> ShownAppearance {
    match WallpaperStore::launcher() {
        Some(store) => appearance.shown(&store),
        None => ShownAppearance { appearance: appearance.clone(), wallpaper_missing: false, wallpaper_stamp: None },
    }
}

pub fn status_of(app: &AppHandle, state: &AppState) -> Status {
    let platform = platform::current();
    let settings = state.settings();
    let data = settings.data_folder();
    let installed = platform.installed(app, &data);
    let content = content::content_folder(&data);
    let game_interface = game_interface::shown(state, &installed);
    let platform_key = manifest::platform_key();
    Status {
        language: settings.language.clone(),
        appearance: shown_appearance(&settings.appearance),
        launcher_version: launcher_version(app),
        capabilities: capabilities_for(&platform_key),
        platform: platform_key,
        data_folder: data.display().to_string(),
        own_data_folder: settings.uses_default_data_folder(),
        check_updates: settings.check_updates,
        auto_update_launcher: settings.auto_update_launcher,
        auto_update_game: settings.auto_update_game,
        last_check: settings.last_check.clone(),
        compatibility_mode: settings.compatibility_mode,
        low_performance_mode: settings.low_performance_mode,
        launch_mode: settings.launch_mode,
        graphics_step: settings.graphics_step,
        extra_args: settings.extra_args.clone(),
        extra_env: settings.extra_env.clone(),
        launcher_ready: state.launcher_ready.lock().unwrap().clone(),
        launcher_replaceable: auto_update::launcher_replaceable(),
        has_previous: platform.has_previous(app, &settings),
        content_installed: installed.content_installed,
        games: games::tiles(&installed),
        content_outdated: installed
            .game
            .as_ref()
            .is_some_and(|g| content::record_is_outdated(installed.content_installed, installed.record.clone(), g.extractor_version)),
        content_loose: content::has_loose_base(&content),
        content_extractor_version: installed.record.as_ref().map(|r| r.extractor_version),
        disc_source_exists: settings.disc_source.as_ref().is_some_and(|d| d.is_file()),
        disc_source: settings.disc_source.as_ref().map(|d| d.display().to_string()),
        game: installed.game,
        signing_ready: public_key(app).is_some(),
        crash_reports: crash::server().map(|_| settings.crash_reports.unwrap_or(false)),
        busy: state.is_busy(),
        game_running: state.game_is_running(),
        auto_start: settings.android.auto_start,
        download_on_notice: settings.android.download_on_notice,
        game_interface,
        game_available: platform.game_available(),
        formats: Formats { images: &disc::IMAGE_EXTENSIONS, archives: &disc::ARCHIVE_EXTENSIONS, unsupported: &disc::UNSUPPORTED_EXTENSIONS },
        links: links::built_in(),
    }
}

#[tauri::command]
pub fn status(app: AppHandle, state: State<'_, AppState>) -> Status {
    status_of(&app, &state)
}

// A loose base pack hides the archive, as in the game.
fn base_file(content: &Path, relative: &str) -> Option<Vec<u8>> {
    if content::has_loose_base(content) {
        return std::fs::read(content.join(content::BASE_PACK).join(relative)).ok();
    }
    crate::pak::read_file(&content.join(content::BASE_ARCHIVE), relative)
}

// A still from the player's own content: never shipped, never uploaded.
#[tauri::command]
pub fn background(state: State<'_, AppState>) -> Option<String> {
    let content = content::content_folder(&state.data_folder());
    BACKGROUNDS.iter().find_map(|relative| {
        let bytes = base_file(&content, relative)?;
        Some(format!("{PNG_DATA_URL}{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
    })
}
