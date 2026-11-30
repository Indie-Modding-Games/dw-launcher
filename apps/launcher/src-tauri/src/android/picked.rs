use std::os::fd::FromRawFd;

use tauri::AppHandle;

use super::contract::command;
use super::plugin::plugin_call;
use super::types::{Opened, PickedArgs};
use super::PickedFile;
use crate::failure::Result;

pub fn open_picked(app: &AppHandle, uri: &str) -> Result<PickedFile> {
    let opened: Opened = plugin_call(app, command::PICKED_OPEN, PickedArgs { uri })?;
    // SAFETY: the plugin detached the descriptor, so this file is its only owner and closes it.
    let file = unsafe { std::fs::File::from_raw_fd(opened.fd) };
    // A source with no display name (a `file://` address, only in the debug self-test) is named by its last segment.
    let name = opened.name.filter(|n| !n.is_empty()).unwrap_or_else(|| uri.rsplit('/').next().unwrap_or_default().to_string());
    Ok(PickedFile { file, name, size: opened.size })
}
