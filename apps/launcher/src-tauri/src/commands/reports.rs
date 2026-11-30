use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::failure::{Failure, Result};
use crate::platform::{self, GamePackage, Sharing};
use crate::reports::Report;
use crate::AppState;

#[tauri::command]
pub async fn list_reports() -> Result<Vec<Report>> {
    platform::current().list_reports().await
}

// The newest report when `name` is empty; `title` is the share sheet's.
#[tauri::command]
pub async fn share_report(app: AppHandle, name: Option<String>, title: Option<String>) -> Result<Report> {
    platform::current().share_report(&app, name, title).await
}

#[tauri::command]
pub async fn share_logs(app: AppHandle, state: State<'_, AppState>, title: Option<String>) -> Result<()> {
    platform::current().share_logs(&app, &state, title).await
}

#[tauri::command]
pub fn open_logs(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    platform::current().require_game_package()?;
    let folder = crate::log::logs_folder(&state.data_folder());
    std::fs::create_dir_all(&folder)?;
    app.opener().open_path(folder.display().to_string(), None::<&str>).map_err(|e| Failure::io(e.to_string()))
}
