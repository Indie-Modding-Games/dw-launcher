use std::path::Path;

use tauri::AppHandle;

use super::contract::command;
use super::plugin::plugin_call;
use super::types::ShareArgs;
use crate::failure::Result;

pub fn share_file(app: &AppHandle, file: &Path, mime: &str, title: Option<&str>) -> Result<()> {
    plugin_call::<serde_json::Value>(app, command::SHARE_FILE, ShareArgs { path: file.to_string_lossy(), mime, title }).map(|_| ())
}
