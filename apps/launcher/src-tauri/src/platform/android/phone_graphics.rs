use tauri::AppHandle;

use super::AndroidPlatform;
use crate::android;
use crate::commands::types::{PhoneGraphics, PhoneScreen};
use crate::failure::{Failure, Result};
use crate::game_settings::{keys, merge_settings};
use crate::graphics_preset::{self as preset, Applied, GraphicsMode, RawDevice};
use crate::layout;
use crate::log_line;
use crate::platform::PhoneGraphicsPreset;
use crate::system_check;
use crate::AppState;

// Keeps every other line; the first time the file is copied beside it so what the player had can be put back. Never
// while the game runs (it saves this file).
fn write_game_settings(state: &AppState, values: &[(&str, String)]) -> Result<()> {
    state.refuse_while_game_runs()?;
    let file = layout::game_settings(&state.data_folder());
    let existing = std::fs::read_to_string(&file).ok();
    if let Some(text) = &existing {
        let backup = file.with_extension(layout::GAME_SETTINGS_BACKUP_EXTENSION);
        if !backup.exists() {
            let _ = std::fs::write(&backup, text);
        }
    }
    let merged = merge_settings(existing.as_deref().unwrap_or(""), values);
    crate::store::write_atomically(&file, merged.as_bytes())
}

fn apply(state: &AppState, applied: Applied, model: &str, provisional: bool) -> Option<Applied> {
    if let Err(failure) = write_game_settings(state, &preset::settings_values(applied.preset)) {
        log_line!("the graphics preset was not written: {failure}");
        return None;
    }
    log_line!("graphics: {:?} written for {model} ({:?}{})", applied.preset, applied.mode, if provisional { ", provisional" } else { "" });
    let mut settings = state.settings.lock().unwrap();
    settings.android.graphics_applied = Some(applied.clone());
    if let Err(failure) = settings.save() {
        log_line!("the graphics choice was not saved: {failure}");
    }
    Some(applied)
}

// With `apply` the preset is also written when it has to be (graphics_preset::needs_write). None when the GPU could
// not be read.
pub(super) fn phone_graphics(app: &AppHandle, state: &AppState, device: Option<&RawDevice>, apply_now: bool) -> Option<PhoneGraphics> {
    let device = device?;
    let vulkan = android::declared_vulkan(app).map(system_check::vulkan_parts);
    let family = preset::gpu_family(&device.renderer, &device.vendor);
    let model = preset::gpu_model(&device.renderer);
    let suggestion = preset::choose(family, &model, &device.screen);
    let fingerprint = preset::fingerprint(family, &model, vulkan.unwrap_or((0, 0)), &device.screen);
    let settings = state.settings();
    let mode = settings.android.graphics_mode;
    let in_use = mode.preset(suggestion);
    let mut applied = settings.android.graphics_applied;
    if apply_now && preset::needs_write(applied.as_ref(), mode, in_use, &fingerprint) {
        applied = apply(state, Applied { fingerprint, mode, preset: in_use }, &model, suggestion.provisional).or(applied);
    }
    let screen = &device.screen;
    Some(PhoneGraphics {
        family,
        gpu: model,
        vulkan: vulkan.filter(|v| *v != (0, 0)).map(|(major, minor)| format!("{major}.{minor}")),
        screen: PhoneScreen { kind: preset::screen_kind(screen), width: screen.width_px, height: screen.height_px, refresh_hz: screen.refresh_hz },
        suggestion,
        mode,
        preset: in_use,
        applied,
    })
}

impl PhoneGraphicsPreset for AndroidPlatform {
    fn set_graphics_mode(&self, app: &AppHandle, state: &AppState, mode: String) -> Result<Option<PhoneGraphics>> {
        let chosen = GraphicsMode::parse(&mode).ok_or_else(|| Failure::io(mode))?;
        state.refuse_while_game_runs()?;
        state.change_settings(|settings| settings.android.graphics_mode = chosen)?;
        let device = android::device_graphics(app);
        Ok(phone_graphics(app, state, device.as_ref(), true))
    }

    fn mirror_launcher_options(&self, state: &AppState) {
        let options = state.settings().android;
        let values = [
            (keys::LAUNCHER_AUTO_START, options.auto_start.to_string()),
            (keys::LAUNCHER_DOWNLOAD_ON_NOTICE, options.download_on_notice.to_string()),
        ];
        if let Err(failure) = write_game_settings(state, &values) {
            log_line!("the game's launcher options were not written: {failure}");
        }
    }
}
