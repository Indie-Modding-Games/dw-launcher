use std::path::{Path, PathBuf};

use tauri::AppHandle;

use super::DesktopPlatform;
use crate::blocking::blocking;
use crate::content::{self, DiscGame};
use crate::disc::{self, Pick};
use crate::events::{self, Task, READ_STEP};
use crate::failure::{code, stop_if_cancelled, Failure, Result};
use crate::game_interface::brings_new_interface;
use crate::layout;
use crate::log_line;
use crate::platform::{Install, Installed};
use crate::releases::Release;
use crate::settings::Settings;
use crate::state::public_key;
use crate::store::{Game, GameStore};
use crate::system_check;
use crate::updates;
use crate::AppState;

impl Install for DesktopPlatform {
    fn installed(&self, _app: &AppHandle, data: &Path) -> Installed {
        let content = content::content_folder(data);
        let game = GameStore::new(data).current();
        Installed {
            new_interface: game.as_ref().is_some_and(|game| brings_new_interface(&game.dir)),
            game,
            content_installed: content::has_base_pack(&content),
            cards_installed: content::has_card_pack(&content),
            record: content::read_record(&content),
        }
    }

    fn game_version(&self, _app: &AppHandle, data: &Path) -> Option<String> {
        GameStore::new(data).current().map(|game| game.version)
    }

    fn has_previous(&self, _app: &AppHandle, settings: &Settings) -> bool {
        GameStore::new(&settings.data_folder()).has_previous()
    }

    fn game_available(&self) -> bool {
        true
    }

    async fn install_disc(&self, app: &AppHandle, state: &AppState, path: String) -> Result<()> {
        let _busy = state.begin()?;
        log_line!("the player picked {path}");
        state.require_space(system_check::INSTALL_BYTES)?;
        install_from(app, state, Path::new(&path)).await
    }

    async fn reextract(&self, app: &AppHandle, state: &AppState, path: Option<String>) -> Result<()> {
        let _busy = state.begin()?;
        state.require_space(system_check::INSTALL_BYTES)?;
        let source = match path {
            Some(path) => PathBuf::from(path),
            None => remembered_disc(state)?,
        };
        install_from(app, state, &source).await
    }

    fn delete_content(&self, _app: &AppHandle, data: &Path) -> Result<()> {
        content::remove_installed(data)
    }
}

pub(super) fn remembered_disc(state: &AppState) -> Result<PathBuf> {
    match state.settings().disc_source {
        Some(path) if path.is_file() => Ok(path),
        Some(path) => Err(Failure::new(code::DISC_MOVED, path.display().to_string())),
        None => Err(Failure::new(code::DISC_MOVED, "")),
    }
}

pub(super) async fn download_game(app: &AppHandle, state: &AppState, release: &Release) -> Result<Game> {
    let (data, key, client, handle) = (state.data_folder(), public_key(app), state.client()?, app.clone());
    updates::install_game(&client, release, &data, key.as_ref(), &state.cancel, move |stage, done, total| events::emit_stage(&handle, stage, done, total)).await
}

// The newest release's game reads the disc (its dwx may carry a fix for reading discs); the installed one when the
// newest cannot be reached.
async fn ensure_game(app: &AppHandle, state: &AppState) -> Result<Game> {
    if let Some(game) = GameStore::new(&state.data_folder()).current() {
        return match state.cached_or_latest().await {
            Ok((release, _)) if updates::is_update(&release, Some(&game)) => {
                log_line!("the game {} is outdated: installing {} before reading the disc", game.version, release.manifest.version);
                download_game(app, state, &release).await
            }
            _ => Ok(game),
        };
    }
    let (release, _) = state
        .cached_or_latest()
        .await
        .map_err(|f| if f.code == code::NETWORK || f.code == code::NO_RELEASE { Failure::new(code::NO_GAME, f.detail) } else { f })?;
    download_game(app, state, &release).await
}

pub(super) async fn install_from(app: &AppHandle, state: &AppState, source: &Path) -> Result<()> {
    let data = state.data_folder();
    let source = std::path::absolute(source).unwrap_or_else(|_| source.to_path_buf());
    let pick = disc::classify(&source)?;
    let unpacked = layout::unpacked_disc(&data);
    let _ = std::fs::remove_dir_all(&unpacked);
    let result = read_disc(app, state, &data, &source, pick, &unpacked).await;
    let _ = std::fs::remove_dir_all(&unpacked);
    result
}

async fn read_disc(app: &AppHandle, state: &AppState, data: &Path, source: &Path, pick: Pick, unpacked: &Path) -> Result<()> {
    let image = match pick {
        Pick::Image(path) => path,
        archive => {
            events::emit_task(app, Task::Unpack, None, None, 0, 0);
            let (app, cancel, target) = (app.clone(), state.cancel.clone(), unpacked.to_path_buf());
            blocking(move || {
                disc::unpack(&archive, &target, &mut |done, total| {
                    stop_if_cancelled(&cancel)?;
                    events::emit_task(&app, Task::Unpack, (total > 0).then(|| done as f64 * 100.0 / total as f64), None, done, total);
                    Ok(())
                })
            })
            .await?
        }
    };
    if let Some(missing) = disc::missing_cue_files(&image).into_iter().next() {
        return Err(Failure::new(code::MISSING_FILE, missing));
    }
    let game = ensure_game(app, state).await?;
    events::emit_task(app, Task::Identify, None, None, 0, 0);
    let (dwx, probe, cancel) = (game.dwx(), image.clone(), state.cancel.clone());
    let disc_game = blocking(move || content::identify_supported(&dwx, &probe, &cancel)).await?;
    events::emit_task(app, Task::Extract, Some(0.0), Some(READ_STEP.into()), 0, 0);
    let (dwx, cancel, handle) = (game.dwx(), state.cancel.clone(), app.clone());
    let (recorded, version, folder) = (source.to_path_buf(), game.extractor_version, data.to_path_buf());
    blocking(move || {
        content::extract(&dwx, &image, disc_game, &recorded, version, &folder, &cancel, |p| {
            events::emit_task(&handle, Task::Extract, Some(f64::from(p.percent)), Some(p.step), 0, 0);
        })
    })
    .await?;
    // "Read the disc again" after an update reads the first game's disc.
    if disc_game != DiscGame::Base {
        return Ok(());
    }
    let source = source.to_path_buf();
    state.change_settings(|settings| settings.disc_source = Some(source))
}
