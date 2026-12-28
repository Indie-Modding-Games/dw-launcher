use tauri::{AppHandle, Manager, State};

use super::status_of;
use super::types::Status;
use crate::crash::{self, Notice};
use crate::failure::Result;
use crate::log_line;
use crate::AppState;

fn send(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { app.state::<AppState>().send_crash_reports().await });
}

// Asked once per start of the page: did the computer go off while the game ran? Also sends what waited.
#[tauri::command]
pub async fn last_session(app: AppHandle, state: State<'_, AppState>) -> Result<Option<Notice>> {
    let (data, player) = (state.data_folder(), state.crash_player());
    let found = tauri::async_runtime::spawn_blocking(move || crash::recover(&data, &player)).await.ok().flatten();
    send(&app);
    Ok(found.and_then(|report| crash::notice(&report, state.settings().crash_reports)))
}

#[tauri::command]
pub fn set_crash_reports(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<Status> {
    state.change_settings(|settings| settings.crash_reports = Some(enabled))?;
    log_line!("crash reports: {enabled}");
    send(&app);
    Ok(status_of(&app, &state))
}
