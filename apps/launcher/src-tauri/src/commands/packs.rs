use tauri::{AppHandle, State};

use super::status_of;
use super::types::{PacksInfo, Status};
use crate::failure::Result;
use crate::platform::{self, TeamPacks};
use crate::AppState;

// Is there a newer set of the team's packs than the game build carries (apps/docs/architecture/android-launcher-bridge.md)?
#[tauri::command]
pub async fn check_packs(app: AppHandle, state: State<'_, AppState>) -> Result<PacksInfo> {
    platform::current().check_packs(&app, &state).await
}

#[tauri::command]
pub async fn update_packs(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    platform::current().update_packs(&app, &state).await?;
    Ok(status_of(&app, &state))
}

// The set in place becomes the previous one, as the desktop rollback does.
#[tauri::command]
pub async fn rollback_packs(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    platform::current().rollback_packs(&app, &state).await?;
    Ok(status_of(&app, &state))
}
