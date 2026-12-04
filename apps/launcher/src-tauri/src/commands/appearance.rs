use std::fs::File;

use tauri::{AppHandle, State};

use super::status_of;
use super::types::Status;
use crate::appearance::{Appearance, WallpaperStore, CUSTOM_WALLPAPER};
use crate::blocking::blocking;
use crate::failure::{detail, Failure, Result};
use crate::log_line;
use crate::AppState;

fn store() -> Result<WallpaperStore> {
    WallpaperStore::launcher().ok_or_else(|| Failure::io(detail::NO_CONFIG_FOLDER))
}

// A picked file is a path on a computer and a content address on Android.
fn open_source(_app: &AppHandle, source: &str) -> Result<File> {
    #[cfg(target_os = "android")]
    if source.contains("://") {
        return Ok(crate::android::open_picked(_app, source)?.file);
    }
    Ok(File::open(source)?)
}

#[tauri::command]
pub fn set_appearance(app: AppHandle, state: State<'_, AppState>, appearance: Appearance) -> Result<Status> {
    let appearance = appearance.checked(&store()?)?;
    state.change_settings(|settings| settings.appearance = appearance)?;
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub async fn set_wallpaper_file(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<Status> {
    let file = open_source(&app, &path)?;
    let kind = blocking(move || store()?.store(file, &path)).await?;
    state.change_settings(|settings| settings.appearance.wallpaper = CUSTOM_WALLPAPER.into())?;
    log_line!("wallpaper: {}", kind.mime());
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub fn remove_wallpaper(app: AppHandle, state: State<'_, AppState>) -> Result<Status> {
    store()?.remove()?;
    state.change_settings(|settings| settings.appearance.wallpaper.clear())?;
    Ok(status_of(&app, &state))
}

#[tauri::command]
pub async fn wallpaper_image() -> Result<String> {
    blocking(|| store()?.data_url()).await
}
