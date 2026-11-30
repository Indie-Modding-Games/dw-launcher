use tauri::{AppHandle, State};

use super::types::PhoneGraphics;
use crate::failure::Result;
use crate::platform::{self, PhoneGraphicsPreset};
use crate::AppState;

// "auto" (again whenever the GPU or screen changes) or one preset by hand, written to the game's settings at once.
#[tauri::command]
pub fn set_graphics_mode(app: AppHandle, state: State<'_, AppState>, mode: String) -> Result<Option<PhoneGraphics>> {
    platform::current().set_graphics_mode(&app, &state, mode)
}
