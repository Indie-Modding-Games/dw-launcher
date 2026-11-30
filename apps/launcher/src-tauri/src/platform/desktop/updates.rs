use tauri::AppHandle;

use super::install::{download_game, install_from, remembered_disc};
use super::DesktopPlatform;
use crate::auto_update::{self, LastCheck};
use crate::blocking::blocking;
use crate::commands::types::UpdateInfo;
use crate::commands::status::launcher_version;
use crate::content;
use crate::events::{self, Task, COOK_STEP};
use crate::failure::{code, Failure, Result};
use crate::log_line;
use crate::manifest;
use crate::platform::GamePackage;
use crate::releases::{self, Release};
use crate::state::public_key;
use crate::store::{Game, GameStore};
use crate::system_check;
use crate::updates;
use crate::AppState;

// The cooked folder and the archive beside the loose pack, with margin.
const CONVERT_BYTES: u64 = 1536 * 1024 * 1024;
const LAUNCHER_VERSION_FIELD: &str = "version";

impl GamePackage for DesktopPlatform {
    fn require_game_package(&self) -> Result<()> {
        Ok(())
    }

    // The loose pack plays as it is when it cannot be converted: no game, a disc to read again, no room.
    async fn convert_content(&self, app: &AppHandle, state: &AppState) -> Result<()> {
        let _busy = state.begin()?;
        let data = state.data_folder();
        let content = content::content_folder(&data);
        let Some(game) = GameStore::new(&data).current() else {
            return Ok(());
        };
        let loose = content::has_loose_base(&content);
        if loose && content::is_outdated(&content, game.extractor_version) {
            log_line!("the loose base pack is read from the disc again before it is converted");
            return Ok(());
        }
        let free = system_check::free_bytes(&data);
        if loose && !system_check::enough(free, CONVERT_BYTES) {
            log_line!("no room to convert the base pack into base.pak: {free:?} free, {CONVERT_BYTES} needed");
            return Ok(());
        }
        if loose {
            events::emit_task(app, Task::Convert, Some(0.0), Some(COOK_STEP.into()), 0, 0);
        }
        let (dwx, cancel, handle) = (game.dwx(), state.cancel.clone(), app.clone());
        blocking(move || {
            content::convert(&dwx, &data, &cancel, |p| {
                events::emit_task(&handle, Task::Convert, Some(f64::from(p.percent)), Some(p.step), 0, 0);
            })
        })
        .await
        .map(drop)
    }

    // `record` is false for the quiet look after an update, which keeps "updated".
    async fn check_updates(&self, app: &AppHandle, state: &AppState, record: bool) -> Result<UpdateInfo> {
        let checked = look_for_updates(app, state).await;
        if record {
            let at = auto_update::now();
            match &checked {
                Ok(info) => {
                    let game = info.game_update.then(|| info.game_version.clone());
                    state.record_check(|_| LastCheck::checked(at, info.launcher_update.clone(), game));
                }
                Err(failure) => state.record_check(|_| LastCheck::failed(at, failure)),
            }
        }
        checked
    }

    // Never back to an older game: after a switch to Stable, the newer test version stays.
    async fn update_game(&self, app: &AppHandle, state: &AppState) -> Result<()> {
        state.refuse_while_game_runs()?;
        let _busy = state.begin()?;
        let (release, cached) = state.cached_or_latest().await?;
        let current = GameStore::new(&state.data_folder()).current();
        refuse_older(&release, current.as_ref())?;
        let installed = match download_game(app, state, &release).await {
            Err(failure) if cached && releases::worth_reading_again(&failure) => {
                let fresh = state.read_releases_again(&failure).await?;
                refuse_older(&fresh, current.as_ref())?;
                download_game(app, state, &fresh).await
            }
            other => other,
        };
        let at = auto_update::now();
        match &installed {
            Ok(game) => state.record_check(|last| last.updated(at, None, Some(game.version.clone()))),
            Err(failure) if failure.code != code::CANCELLED => state.record_check(|_| LastCheck::failed(at, failure)),
            Err(_) => {}
        }
        read_disc_again_if_needed(app, state, &installed?, "the new game").await
    }

    async fn rollback_game(&self, app: &AppHandle, state: &AppState) -> Result<()> {
        let _busy = state.begin()?;
        let game = GameStore::new(&state.data_folder()).rollback()?;
        log_line!("back to the game {}", game.version);
        read_disc_again_if_needed(app, state, &game, "the previous game").await
    }
}

fn refuse_older(release: &Release, current: Option<&Game>) -> Result<()> {
    if updates::is_update(release, current) {
        return Ok(());
    }
    Err(Failure::new(code::UP_TO_DATE, release.manifest.version.clone()))
}

async fn read_disc_again_if_needed(app: &AppHandle, state: &AppState, game: &Game, which: &str) -> Result<()> {
    if !content::is_outdated(&content::content_folder(&state.data_folder()), game.extractor_version) {
        return Ok(());
    }
    log_line!("{which} reads discs differently: reading the disc again");
    let source = remembered_disc(state)?;
    install_from(app, state, &source).await
}

async fn newer_launcher(state: &AppState, release: &Release, current: &str) -> Result<Option<String>> {
    let Some(asset) = release.launcher_manifest() else {
        return Ok(None);
    };
    let Ok(text) = state.client()?.fetch_text(asset).await else {
        return Ok(None);
    };
    Ok(serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v.get(LAUNCHER_VERSION_FIELD)?.as_str().map(str::to_string))
        .filter(|v| manifest::is_newer(v, Some(current))))
}

async fn look_for_updates(app: &AppHandle, state: &AppState) -> Result<UpdateInfo> {
    let release = state.latest_release().await?;
    let data = state.data_folder();
    let game = GameStore::new(&data).current();
    let launcher_update = newer_launcher(state, &release, &launcher_version(app)).await?;
    let game_update = updates::is_update(&release, game.as_ref());
    log_line!(
        "release {} ({} channel): game {} (update: {game_update}), launcher {launcher_update:?}",
        release.tag,
        state.channel(),
        release.manifest.version
    );
    let settings = state.settings();
    let signing = public_key(app).is_some();
    let content = content::content_folder(&data);
    let (running, busy) = (state.game_is_running(), state.is_busy());
    let ready = state.launcher_ready.lock().unwrap().clone();
    let launcher_plan = auto_update::plan(auto_update::Facts {
        found: launcher_update.is_some(),
        automatic: settings.auto_update_launcher,
        can_install: signing && auto_update::launcher_replaceable(),
        game_running: running,
        busy,
        installed: ready.is_some() && ready == launcher_update,
    });
    let game_plan = auto_update::plan(auto_update::Facts {
        found: game_update,
        automatic: settings.auto_update_game,
        // The first install goes through the disc screen; an outdated content is read first.
        can_install: signing && game.is_some() && content::has_base_pack(&content) && !game.as_ref().is_some_and(|g| content::is_outdated(&content, g.extractor_version)),
        game_running: running,
        busy,
        installed: false,
    });
    Ok(UpdateInfo {
        release_name: release.name.clone(),
        tag: release.tag.clone(),
        notes: release.notes.clone(),
        published_at: release.published_at.clone(),
        prerelease: release.prerelease,
        game_version: release.manifest.version.clone(),
        game_update,
        download_bytes: updates::download_size(&release),
        reads_disc_again: game.as_ref().is_some_and(|g| g.extractor_version != Some(release.manifest.extractor_version)),
        launcher_update,
        launcher_plan,
        game_plan,
    })
}
