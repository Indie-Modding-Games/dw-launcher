use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::failure::{code, Failure, Result};
use crate::log_line;
use crate::species::{LoadReport, Species, SpeciesStore};
use crate::AppState;

#[derive(Serialize)]
pub struct SpeciesView {
    species: Vec<Species>,
    report: Option<LoadReport>,
}

fn store(state: &AppState) -> SpeciesStore {
    SpeciesStore::new(&state.data_folder())
}

fn view(state: &AppState, language: &str) -> SpeciesView {
    let store = store(state);
    SpeciesView { species: store.list(language), report: store.load_report() }
}

#[tauri::command]
pub fn species_list(state: State<'_, AppState>, language: String) -> SpeciesView {
    view(&state, &language)
}

/// What the Android file picker gives: an address the game cannot open, copied in first.
const PICKED_PREFIX: &str = "content://";
#[cfg(target_os = "android")]
const PICKED_COPY: &str = ".picked.zip";

#[cfg(target_os = "android")]
fn copy_picked(app: &AppHandle, uri: &str, folder: &Path) -> Result<PathBuf> {
    let mut picked = crate::android::open_picked(app, uri)?;
    std::fs::create_dir_all(folder)?;
    let copy = folder.join(PICKED_COPY);
    std::io::copy(&mut picked.file, &mut std::fs::File::create(&copy)?)?;
    Ok(copy)
}

#[cfg(not(target_os = "android"))]
fn copy_picked(_app: &AppHandle, uri: &str, _folder: &Path) -> Result<PathBuf> {
    Err(Failure::new(code::IO, format!("{uri}: a picked address only opens on Android")))
}

/// The package as a file the store can read: a picked `content://` address is copied into the
/// store's folder (and removed after the install).
fn local_package(app: &AppHandle, path: &str, folder: &Path) -> Result<(PathBuf, bool)> {
    if path.starts_with(PICKED_PREFIX) {
        return copy_picked(app, path, folder).map(|copy| (copy, true));
    }
    Ok((PathBuf::from(path), false))
}

/// Installs the package at `path` (a file, or a picked address copied into `folder`) with
/// `install`, away from the window's thread, and logs what came of it.
pub(crate) async fn install_picked(
    app: &AppHandle,
    path: &str,
    folder: &Path,
    kind: &str,
    install: impl FnOnce(&Path) -> Result<String> + Send + 'static,
) -> Result<String> {
    log_line!("installing the {kind} package {path}");
    let (package, copied) = local_package(app, path, folder)?;
    let id = tauri::async_runtime::spawn_blocking(move || {
        let installed = install(&package);
        if copied {
            let _ = std::fs::remove_file(&package);
        }
        installed
    })
    .await
    .map_err(|e| Failure::new(code::IO, e.to_string()))?
    .inspect_err(|f| log_line!("the {kind} package was refused: {f}"))?;
    log_line!("installed the {kind} {id}");
    Ok(id)
}

#[tauri::command]
pub async fn species_install(app: AppHandle, state: State<'_, AppState>, path: String, language: String) -> Result<SpeciesView> {
    let store = store(&state);
    let folder = store.folder().to_path_buf();
    install_picked(&app, &path, &folder, "species", move |package| store.install(package)).await?;
    Ok(view(&state, &language))
}

#[tauri::command]
pub fn species_set_enabled(state: State<'_, AppState>, id: String, enabled: bool, language: String) -> Result<SpeciesView> {
    store(&state).set_enabled(&id, enabled)?;
    log_line!("the species {id} is {}", if enabled { "on" } else { "off" });
    Ok(view(&state, &language))
}

#[tauri::command]
pub fn species_move(state: State<'_, AppState>, id: String, step: isize, language: String) -> Result<SpeciesView> {
    store(&state).move_by(&id, step)?;
    Ok(view(&state, &language))
}

#[tauri::command]
pub fn species_remove(state: State<'_, AppState>, id: String, language: String) -> Result<SpeciesView> {
    store(&state).remove(&id)?;
    log_line!("removed the species {id}");
    Ok(view(&state, &language))
}
