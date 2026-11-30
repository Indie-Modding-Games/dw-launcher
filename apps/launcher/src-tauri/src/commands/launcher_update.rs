use tauri::{AppHandle, State};

use super::types::LauncherInstalled;
use crate::auto_update::{self, LastCheck};
use crate::failure::{Failure, Result};
use crate::platform::{self, GamePackage, LauncherUpdate};
use crate::AppState;

// The new launcher runs from the next start (restart_launcher, or the next time the player opens it).
#[tauri::command]
pub async fn install_launcher_update(app: AppHandle, state: State<'_, AppState>) -> Result<LauncherInstalled> {
    state.refuse_while_game_runs()?;
    let _busy = state.begin()?;
    let installed = platform::current().download_launcher(&app, &state).await;
    let at = auto_update::now();
    match &installed {
        Ok(version) => {
            *state.launcher_ready.lock().unwrap() = Some(version.clone());
            state.record_check(|last| last.updated(at, Some(version.clone()), None));
        }
        Err(failure) => state.record_check(|_| LastCheck::failed(at, failure)),
    }
    installed.map(|version| LauncherInstalled { version })
}

#[tauri::command]
pub fn restart_launcher(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    let platform = platform::current();
    platform.require_game_package()?;
    state.refuse_while_game_runs()?;
    if state.is_busy() {
        return Err(Failure::busy());
    }
    if let Some(marker) = &state.run_marker {
        marker.clear();
    }
    platform.install_pending_launcher(&state);
    app.restart();
}
