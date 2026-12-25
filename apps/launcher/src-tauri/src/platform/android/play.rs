use std::path::Path;

use tauri::AppHandle;

use super::install::installed_content;
use super::phone_graphics::phone_graphics;
use super::AndroidPlatform;
use crate::android;
use crate::commands::types::PhoneGraphics;
use crate::failure::{code, detail, Failure, Result};
use crate::log_line;
use crate::graphics_preset::RawDevice;
use crate::platform::{AutoStart, Play, PlayCheck};
use crate::system_check::{self, GraphicsCheck};
use crate::AppState;

// dw-android's probe/: runs the game's own check outside its activity.
const PROBE: &str = "dwe-probe";

fn has_content(app: &AppHandle) -> bool {
    installed_content(app).is_some_and(|c| c.has_base)
}

async fn engine_check(state: &AppState, device: Option<&RawDevice>, again: bool) -> Option<GraphicsCheck> {
    let game = android::bundled_game()?;
    let compatibility = state.settings().compatibility_mode;
    let mut kept = state.graphics.lock().await;
    if let Some((dir, floor, check)) = kept.as_ref() {
        if !again && *dir == game.dir && *floor == compatibility {
            return Some(check.clone());
        }
    }
    let (probed, device) = (game.clone(), device.cloned());
    let check = tauri::async_runtime::spawn_blocking(move || {
        system_check::check_phone(&android::program(PROBE), &probed, compatibility, device.as_ref())
    })
    .await
    .ok()
    .flatten()?;
    *kept = Some((game.dir, compatibility, check.clone()));
    Some(check)
}

impl Play for AndroidPlatform {
    const PLAY_CHECKS: &'static [PlayCheck] = &[PlayCheck::Running, PlayCheck::Busy, PlayCheck::Content];

    fn has_game(&self, _data: &Path) -> bool {
        android::bundled_game().is_some()
    }

    // The game would send the player back by itself, but saying why here is kinder.
    fn content_missing(&self, app: &AppHandle, _data: &Path) -> Option<Failure> {
        (!has_content(app)).then(|| Failure::new(code::MISSING_FILE, detail::CONTENT))
    }

    // The game reads its settings when it starts: the preset for this GPU and screen goes in first.
    async fn play(&self, app: &AppHandle, state: &AppState, picks: &[String]) -> Result<()> {
        if let Some(device) = android::device_graphics(app) {
            phone_graphics(app, state, Some(&device), true);
        }
        log_line!("starting the game's activity");
        let game = android::bundled_game().ok_or_else(|| Failure::new(code::NO_GAME, ""))?;
        let settings = state.settings();
        let args: Vec<String> = picks.iter().cloned().chain(settings.game_args()).collect();
        android::play(app, &game, &settings.data_folder(), settings.uses_default_data_folder(), settings.graphics_flags(), &args)
    }

    // The engine answers for itself; what the phone declares is only for a package without the probe or a probe that
    // does not answer. A first run, or another GPU or screen, writes the preset to the game's settings.
    async fn graphics(&self, app: &AppHandle, state: &AppState, again: bool) -> (Option<GraphicsCheck>, Option<PhoneGraphics>) {
        let device = android::device_graphics(app);
        let phone = phone_graphics(app, state, device.as_ref(), true);
        let graphics = match engine_check(state, device.as_ref(), again).await {
            Some(check) => Some(check),
            None => android::declared_vulkan(app).map(|declared| system_check::check_declared_vulkan(declared, device.as_ref())),
        };
        (graphics, phone)
    }
}

impl AutoStart for AndroidPlatform {
    fn content_ready(&self, app: &AppHandle) -> bool {
        android::game_app(app).installed && has_content(app)
    }

    fn opened_by_game(&self, app: &AppHandle) -> bool {
        android::opened_by_game(app)
    }
}
