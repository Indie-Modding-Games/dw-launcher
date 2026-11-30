use std::path::PathBuf;

use tauri::{AppHandle, State};

use super::status_of;
use super::types::Status;
use crate::failure::{Failure, Result};
use crate::graphics_step::GraphicsStep;
use crate::log_line;
use crate::platform::{self, GamePackage};
use crate::releases::UpdateChannel;
use crate::settings::{self, GraphicsSwitch, LaunchMode, Settings};
use crate::AppState;

const LAUNCHER_UPDATES: &str = "launcher";
const GAME_UPDATES: &str = "game";

fn changed(app: &AppHandle, state: &AppState, change: impl FnOnce(&mut Settings)) -> Result<Status> {
    state.change_settings(change)?;
    Ok(status_of(app, state))
}

// Back on the graphics card after an early failure moved the automatic start down.
#[tauri::command]
pub fn reset_graphics_step(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    state.change_settings(|settings| {
        settings.graphics_step = GraphicsStep::Card;
        settings.graphics_step_gpu.clear();
    })?;
    log_line!("graphics step back to the card");
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub fn set_language(app: AppHandle, state: State<'_, AppState>, language: String) -> Result<Status> {
    if !settings::is_language(&language) {
        return Err(Failure::io(language));
    }
    changed(&app, &state, |settings| settings.language = language)
}

#[tauri::command]
pub fn set_check_updates(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<Status> {
    changed(&app, &state, |settings| settings.check_updates = enabled)
}

#[tauri::command]
pub fn set_auto_update(app: AppHandle, state: State<'_, AppState>, what: String, enabled: bool) -> Result<Status> {
    let pick: fn(&mut Settings) -> &mut bool = match what.as_str() {
        LAUNCHER_UPDATES => |settings| &mut settings.auto_update_launcher,
        GAME_UPDATES => |settings| &mut settings.auto_update_game,
        _ => return Err(Failure::io(what)),
    };
    changed(&app, &state, |settings| *pick(settings) = enabled)
}

// The release kept from the last check belongs to the other channel: dropped, and the page looks again.
#[tauri::command]
pub fn set_update_channel(app: AppHandle, state: State<'_, AppState>, channel: String) -> Result<Status> {
    let chosen = UpdateChannel::parse(&channel).ok_or_else(|| Failure::io(channel))?;
    state.change_settings(|settings| settings.update_channel = chosen)?;
    *state.release.lock().unwrap() = None;
    log_line!("update channel: {chosen}");
    Ok(status_of(&app, &state))
}

// --compatible changes the GPU check, so the page checks again.
#[tauri::command]
pub fn set_graphics_switch(app: AppHandle, state: State<'_, AppState>, switch: GraphicsSwitch, enabled: bool) -> Result<Status> {
    state.change_settings(|settings| settings.set_graphics_switch(switch, enabled))?;
    log_line!("graphics switch {switch:?}: {enabled}");
    Ok(status_of(&app, &state))
}

// Saved as typed: each start leaves out a line that makes no sense.
#[tauri::command]
pub fn set_launch_options(app: AppHandle, state: State<'_, AppState>, mode: LaunchMode, args: String, env: String) -> Result<Status> {
    state.change_settings(|settings| {
        settings.launch_mode = mode;
        settings.extra_args = args;
        settings.extra_env = env;
    })?;
    log_line!("launch mode: {mode}");
    Ok(status_of(&app, &state))
}

// Nothing is moved: the new folder starts empty unless it already has the game. None: back to the game's own folder.
#[tauri::command]
pub fn set_data_folder(app: AppHandle, state: State<'_, AppState>, path: Option<String>) -> Result<Status> {
    platform::current().require_game_package()?;
    let _busy = state.begin()?;
    state.change_settings(|settings| settings.data_folder = path.map(PathBuf::from).filter(|p| p.is_absolute()))?;
    let data = state.data_folder();
    crate::log::open(&data);
    log_line!("data folder: {}", data.display());
    *state.release.lock().unwrap() = None;
    Ok(status_of(&app, &state))
}
