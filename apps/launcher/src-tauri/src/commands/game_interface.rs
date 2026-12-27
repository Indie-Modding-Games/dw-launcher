use tauri::{AppHandle, State};

use super::status_of;
use super::types::Status;
use crate::failure::{detail, Failure, Result};
use crate::game_interface::{kept_choice, needs_preset, setting_for, Interface, Shown, PRESET_FOR};
use crate::game_settings;
use crate::log_line;
use crate::platform::{self, Install, Installed};
use crate::AppState;

/// None when the installed game has only its own interface: the page offers no choice.
pub fn shown(state: &AppState, installed: &Installed) -> Option<Shown> {
    if !installed.new_interface {
        return None;
    }
    // Settings that do not read are not written either, and the game opens with its own interface.
    Some(match game_settings::read_file(&state.game_settings_file()) {
        Ok(settings) => kept_choice(PRESET_FOR, &settings).unwrap_or(Shown::New),
        Err(_) => Shown::Classic,
    })
}

/// The new interface for a player who never chose one, right before the game reads its settings.
pub fn preset(state: &AppState, installed: &Installed) {
    let written = game_settings::read_file(&state.game_settings_file()).and_then(|settings| {
        if !needs_preset(PRESET_FOR, installed.new_interface, &settings) {
            return Ok(false);
        }
        state.write_game_settings(&setting_for(Interface::New)).map(|()| true)
    });
    match written {
        Ok(true) => log_line!("game interface: the new one, preset"),
        Ok(false) => {}
        Err(failure) => log_line!("the game's interface was not preset: {failure}"),
    }
}

// Waits for a start in progress, so the settings never change under a game that is opening.
#[tauri::command]
pub async fn set_game_interface(app: AppHandle, state: State<'_, AppState>, interface: Interface) -> Result<Status> {
    let _gate = state.play_gate.lock().await;
    state.refuse_while_game_runs()?;
    if !platform::current().installed(&app, &state.data_folder()).new_interface {
        return Err(Failure::io(detail::NO_NEW_INTERFACE));
    }
    state.write_game_settings(&setting_for(interface))?;
    log_line!("game interface: {interface:?}");
    Ok(status_of(&app, &state))
}
