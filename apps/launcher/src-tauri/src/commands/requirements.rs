use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use super::types::Requirements;
use crate::failure::{Failure, Result};
use crate::platform::{self, GamePackage, Play};
use crate::system_check::{self, Vendor, AMD_PAGE, INTEL_PAGE, NVIDIA_PAGE, WINDOWS_GRAPHICS, WINDOWS_GRAPHICS_PAGE, WINDOWS_UPDATE, WINDOWS_UPDATE_PAGE};
use crate::AppState;

const DRIVER_PAGES: [(&str, Vendor); 3] = [(NVIDIA_PAGE, Vendor::Nvidia), (AMD_PAGE, Vendor::Amd), (INTEL_PAGE, Vendor::Intel)];
const WINDOWS_PAGES: [(&str, &str); 2] = [(WINDOWS_UPDATE_PAGE, WINDOWS_UPDATE), (WINDOWS_GRAPHICS_PAGE, WINDOWS_GRAPHICS)];

// `again` checks the GPU once more, after the player fixed it.
#[tauri::command]
pub async fn check_system(app: AppHandle, state: State<'_, AppState>, again: Option<bool>) -> Result<Requirements> {
    let data = state.data_folder();
    let space = system_check::space(&data, system_check::free_bytes(&data));
    let (graphics, phone) = platform::current().graphics(&app, &state, again.unwrap_or(false)).await;
    Ok(Requirements { os: std::env::consts::OS, space, graphics, phone })
}

// Only the addresses system_check knows.
fn page_url(page: &str) -> Option<&'static str> {
    let maker = DRIVER_PAGES.iter().find(|(name, _)| *name == page).and_then(|&(_, vendor)| system_check::driver_page(vendor));
    let windows = || WINDOWS_PAGES.iter().filter(|_| cfg!(windows)).find(|(name, _)| *name == page).map(|&(_, url)| url);
    maker.or_else(windows)
}

#[tauri::command]
pub fn open_driver_page(app: AppHandle, page: String) -> Result<()> {
    platform::current().require_game_package()?;
    let url = page_url(&page).ok_or_else(|| Failure::io(page.clone()))?;
    app.opener().open_url(url, None::<&str>).map_err(|e| Failure::io(e.to_string()))
}
