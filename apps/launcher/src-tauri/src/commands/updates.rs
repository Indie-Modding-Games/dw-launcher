use tauri::{AppHandle, State};

use super::status_of;
use super::types::{Status, UpdateInfo};
use crate::failure::Result;
use crate::platform::{self, GamePackage};
use crate::AppState;

// `record_result` false: the quiet look after an update, which keeps "updated".
#[tauri::command]
pub async fn check_updates(app: AppHandle, state: State<'_, AppState>, record_result: Option<bool>) -> Result<UpdateInfo> {
    platform::current().check_updates(&app, &state, record_result.unwrap_or(true)).await
}

// When the new game reads discs differently, the remembered disc is read again (or the page is told it moved).
#[tauri::command]
pub async fn update_game(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    platform::current().update_game(&app, &state).await?;
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub async fn rollback_game(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    platform::current().rollback_game(&app, &state).await?;
    Ok(status_of(&app, &state))
}
