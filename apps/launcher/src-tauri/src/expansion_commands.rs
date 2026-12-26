use serde::Serialize;
use tauri::{AppHandle, State};

use crate::expansions::{Expansion, ExpansionStore};
use crate::extras;
use crate::failure::Result;
use crate::log_line;
use crate::species_commands::install_picked;
use crate::AppState;

#[derive(Serialize)]
pub struct ExpansionsView {
    expansions: Vec<Expansion>,
    /// The player removed some of the team's: they can be brought back.
    removed: bool,
}

fn store(state: &AppState) -> ExpansionStore {
    let data = state.data_folder();
    ExpansionStore::new(&data).with_parts(extras::parts(&data))
}

fn view(state: &AppState, language: &str) -> ExpansionsView {
    ExpansionsView { expansions: store(state).list(language), removed: extras::has_removed(&state.data_folder()) }
}

#[tauri::command]
pub fn expansions_list(state: State<'_, AppState>, language: String) -> ExpansionsView {
    view(&state, &language)
}

#[tauri::command]
pub async fn expansion_install(app: AppHandle, state: State<'_, AppState>, path: String, language: String) -> Result<ExpansionsView> {
    let store = store(&state);
    let folder = store.folder().to_path_buf();
    install_picked(&app, &path, &folder, "expansion", move |package| store.install(package).map(|ids| ids.join(", "))).await?;
    Ok(view(&state, &language))
}

#[tauri::command]
pub fn expansion_set_enabled(state: State<'_, AppState>, id: String, enabled: bool, language: String) -> Result<ExpansionsView> {
    store(&state).set_enabled(&id, enabled)?;
    log_line!("the expansion {id} is {}", if enabled { "on" } else { "off" });
    Ok(view(&state, &language))
}

#[tauri::command]
pub fn expansion_move(state: State<'_, AppState>, id: String, step: isize, language: String) -> Result<ExpansionsView> {
    store(&state).move_by(&id, step)?;
    Ok(view(&state, &language))
}

#[tauri::command]
pub fn expansion_remove(state: State<'_, AppState>, id: String, language: String) -> Result<ExpansionsView> {
    store(&state).remove(&id)?;
    log_line!("removed the expansion {id}");
    Ok(view(&state, &language))
}

/// The team's expansions the player removed may come again; sync_extras brings them.
#[tauri::command]
pub fn expansions_restore(state: State<'_, AppState>) -> Result<()> {
    let Ok(_only) = state.extras.try_lock() else { return Ok(()) };
    extras::forget_removed(&state.data_folder())
}
