use tauri::{AppHandle, State};

use super::status_of;
use super::types::Status;
use crate::platform::{self, GamePackage, Install};
use crate::failure::Result;
use crate::AppState;

#[tauri::command]
pub async fn install_disc(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<Status> {
    platform::current().install_disc(&app, &state, path).await?;
    Ok(status_of(&app, &state))
}

// Without a file, the one the content was read from.
#[tauri::command]
pub async fn reextract(app: AppHandle, state: State<'_, AppState>, path: Option<String>) -> Result<Status> {
    platform::current().reextract(&app, &state, path).await?;
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub async fn install_documents(app: AppHandle, state: State<'_, AppState>, uris: Vec<String>) -> Result<Status> {
    platform::current().install_documents(&app, &state, uris).await?;
    Ok(status_of(&app, &state))
}

// Run when the launcher opens: cooks the loose base pack of an install from before base.pak into base.pak.
#[tauri::command]
pub async fn convert_content(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    platform::current().convert_content(&app, &state).await?;
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub fn delete_content(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    state.refuse_while_game_runs()?;
    let _busy = state.begin()?;
    platform::current().delete_content(&app, &state.data_folder())?;
    Ok(status_of(&app, &state))
}
