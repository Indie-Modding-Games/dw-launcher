use std::path::{Path, PathBuf};

use tauri::AppHandle;

use super::AndroidPlatform;
use crate::android;
use crate::android_content::{self, previous_packs_usable, ContentStorage, InstalledContent};
use crate::blocking::blocking;
use crate::failure::{code, Failure, Result};
use crate::game_interface::declares_new_interface;
use crate::layout::STAGE_FOLDER;
use crate::log_line;
use crate::platform::{Install, Installed};
use crate::settings::Settings;
use crate::store::Game;
use crate::system_check::INSTALL_BYTES;
use crate::AppState;

pub(super) fn installed_content(app: &AppHandle) -> Option<InstalledContent> {
    android_content::storage(app).installed()
}

// `content://` addresses from the system's file picker: a disc image, an archive, or a CUE sheet with its BIN files.
async fn install_picked(app: &AppHandle, state: &AppState, uris: Vec<String>) -> Result<()> {
    state.refuse_while_game_runs()?;
    let _busy = state.begin()?;
    log_line!("the player picked {} document(s): {}", uris.len(), uris.join(", "));
    state.require_space(INSTALL_BYTES)?;
    let (handle, data, cancel) = (app.clone(), state.data_folder(), state.cancel.clone());
    blocking(move || android_content::install_picked(&handle, &data, &cancel, &uris)).await
}

// The game is a second Activity of this app: its content is asked through the game's storage.
impl Install for AndroidPlatform {
    fn installed(&self, app: &AppHandle, _data: &Path) -> Installed {
        let app_info = android::game_app(app);
        let environment = android::environment(app).unwrap_or_default();
        let content = if app_info.installed { installed_content(app) } else { None };
        Installed {
            content_installed: content.as_ref().map_or(app_info.installed, |c| c.has_base),
            cards_installed: content.as_ref().is_some_and(|c| c.has_cards),
            record: content.and_then(|c| c.record),
            // The game copies the APK's packs when it starts, so what the APK declares is enough.
            new_interface: app_info.installed && environment.ui_addons.is_some_and(|declared| declares_new_interface(&declared)),
            game: app_info.installed.then(|| Game {
                dir: PathBuf::new(),
                version: app_info.version_name.unwrap_or_default(),
                commit: String::new(),
                extractor_version: environment.extractor_version,
            }),
        }
    }

    // The APK's own version is the launcher's; the release build says which game it carries.
    fn game_version(&self, _app: &AppHandle, _data: &Path) -> Option<String> {
        option_env!("DWE_LAUNCHER_GAME_VERSION").map(|version| version.trim_start_matches('v').to_string()).filter(|version| !version.is_empty())
    }

    // The engine is in the APK, so going back means the team's packs kept for this game build.
    fn has_previous(&self, app: &AppHandle, settings: &Settings) -> bool {
        let storage = android_content::storage(app);
        let version = storage.game_version();
        previous_packs_usable(storage.has_previous_packs(), settings.android.packs_previous.as_ref(), version.as_deref())
    }

    fn game_available(&self) -> bool {
        android::game_available()
    }

    async fn install_disc(&self, app: &AppHandle, state: &AppState, path: String) -> Result<()> {
        install_picked(app, state, vec![path]).await
    }

    // The picker's access ends with the pick: without a file the page asks for it.
    async fn reextract(&self, app: &AppHandle, state: &AppState, path: Option<String>) -> Result<()> {
        match path {
            Some(uri) => install_picked(app, state, vec![uri]).await,
            None => Err(Failure::new(code::DISC_MOVED, "")),
        }
    }

    // Several documents at once, so that a CUE sheet comes with its BIN files.
    async fn install_documents(&self, app: &AppHandle, state: &AppState, uris: Vec<String>) -> Result<()> {
        install_picked(app, state, uris).await
    }

    fn delete_content(&self, app: &AppHandle, data: &Path) -> Result<()> {
        android_content::storage(app).delete_content()?;
        let _ = std::fs::remove_dir_all(data.join(STAGE_FOLDER));
        Ok(())
    }
}
