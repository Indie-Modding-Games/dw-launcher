use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use tauri::AppHandle;

use super::AndroidPlatform;
use crate::android_content::{self, packs_for_game, packs_update_needed, previous_packs_usable, records_after_send, swap_records, ContentStorage, PacksApplied, PACKS_PLATFORM};
use crate::autostart;
use crate::blocking::blocking;
use crate::commands::types::PacksInfo;
use crate::events;
use crate::failure::{code, Failure, Result};
use crate::layout;
use crate::log_line;
use crate::platform::TeamPacks;
use crate::releases::Release;
use crate::state::public_key;
use crate::store;
use crate::updates;
use crate::AppState;

struct Records {
    applied: Option<PacksApplied>,
    previous: Option<PacksApplied>,
    download_on_notice: bool,
}

// Read together so a rollback in between cannot mix them.
fn records(state: &AppState) -> Records {
    let android = state.settings().android;
    Records { applied: android.packs_applied, previous: android.packs_previous, download_on_notice: android.download_on_notice }
}

fn game_version(app: &AppHandle) -> Option<String> {
    android_content::storage(app).game_version()
}

fn update_needed(release: &Release, game_version: Option<&str>, records: &Records) -> bool {
    packs_update_needed(&release.manifest.version, game_version, records.applied.as_ref(), records.previous.as_ref())
}

// `no-android-pack` while no release has the phone's package in its game-manifest.json.
async fn packs_release(state: &AppState) -> Result<Release> {
    state.client()?.latest_for(PACKS_PLATFORM).await.map_err(|failure| {
        if failure.code == code::NO_RELEASE {
            Failure::new(code::NO_ANDROID_PACK, failure.detail)
        } else {
            failure
        }
    })
}

async fn send_packs(app: &AppHandle, archive: &Path, folder: &Path, cancel: &Arc<AtomicBool>) -> Result<()> {
    let (handle, archive, folder, cancel) = (app.clone(), archive.to_path_buf(), folder.to_path_buf(), cancel.clone());
    blocking(move || {
        let _ = std::fs::remove_dir_all(&folder);
        store::unpack_tar_xz(&archive, &folder)?;
        android_content::send_packs(&handle, &folder, &cancel)
    })
    .await
}

async fn download_packs(app: &AppHandle, state: &AppState, release: &Release, package: &str) -> Result<PathBuf> {
    let (data, key, client, handle) = (state.data_folder(), public_key(app), state.client()?, app.clone());
    updates::fetch_verified(&client, release, package, &data, key.as_ref(), &state.cancel, move |stage, done, total| {
        events::emit_stage(&handle, stage, done, total)
    })
    .await
}

impl TeamPacks for AndroidPlatform {
    async fn check_packs(&self, app: &AppHandle, state: &AppState) -> Result<PacksInfo> {
        let release = packs_release(state).await?;
        let game_version = game_version(app);
        let Some(package) = packs_for_game(&release.manifest, game_version.as_deref()) else {
            return Ok(PacksInfo { version: game_version.unwrap_or_default(), bytes: 0, available: false, download_now: false });
        };
        let records = records(state);
        let available = update_needed(&release, game_version.as_deref(), &records);
        let bytes = release.manifest.package(&package).map_or(0, |p| p.size);
        let download_now = autostart::download_on_notice(records.download_on_notice, available, state.game_is_running(), state.is_busy());
        Ok(PacksInfo { version: release.manifest.version, bytes, available, download_now })
    }

    // Size, SHA-256 and minisign signature are checked as for a game package.
    async fn update_packs(&self, app: &AppHandle, state: &AppState) -> Result<()> {
        state.refuse_while_game_runs()?;
        let _busy = state.begin()?;
        let release = packs_release(state).await?;
        let game_version = game_version(app);
        let records = records(state);
        let package = packs_for_game(&release.manifest, game_version.as_deref());
        let Some(package) = package.filter(|_| update_needed(&release, game_version.as_deref(), &records)) else {
            return Err(Failure::new(code::UP_TO_DATE, release.manifest.version));
        };
        let archive = download_packs(app, state, &release, &package).await?;
        let folder = layout::staged_packs(&state.data_folder());
        let sent = send_packs(app, &archive, &folder, &state.cancel).await;
        let _ = std::fs::remove_file(&archive);
        let _ = std::fs::remove_dir_all(&folder);
        sent?;
        let kept = android_content::storage(app).has_previous_packs();
        let (now, previous) = records_after_send(records.applied.as_ref(), game_version.as_deref(), &release.manifest.version, kept);
        state.change_settings(|settings| {
            settings.android.packs_applied = Some(now);
            settings.android.packs_previous = previous;
        })?;
        log_line!("the team's packs {} were sent to the game", release.manifest.version);
        Ok(())
    }

    // A set kept for another game build, or without its record, is not one to go back to.
    async fn rollback_packs(&self, app: &AppHandle, state: &AppState) -> Result<()> {
        state.refuse_while_game_runs()?;
        let _busy = state.begin()?;
        let record = state.settings().android.packs_previous;
        if !previous_packs_usable(true, record.as_ref(), game_version(app).as_deref()) {
            return Err(Failure::new(code::NO_PREVIOUS, ""));
        }
        let handle = app.clone();
        blocking(move || android_content::storage(&handle).rollback_packs()).await?;
        state.change_settings(|settings| swap_records(&mut settings.android.packs_applied, &mut settings.android.packs_previous))?;
        log_line!("back to the previous set of the team's packs");
        Ok(())
    }
}
