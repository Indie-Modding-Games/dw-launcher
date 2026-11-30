use tauri::AppHandle;

use super::contract::command;
use super::plugin::plugin_call;
use super::types::{Declared, ReturnedFrom};
use crate::graphics_preset::RawDevice;

pub fn declared_vulkan(app: &AppHandle) -> Option<u32> {
    plugin_call::<Declared>(app, command::VULKAN, ()).ok().map(|d| d.version)
}

pub fn device_graphics(app: &AppHandle) -> Option<RawDevice> {
    plugin_call(app, command::GPU_INFO, ())
        .inspect_err(|failure| crate::log_line!("the phone's GPU could not be read: {failure}"))
        .ok()
}

pub fn opened_by_game(app: &AppHandle) -> bool {
    // Unknown: assume it was the game, so the automatic start never traps the player.
    plugin_call::<ReturnedFrom>(app, command::OPENED_BY_GAME, ()).map(|o| o.from_game).unwrap_or(true)
}
