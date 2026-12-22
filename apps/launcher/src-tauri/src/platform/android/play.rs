use std::path::Path;

use tauri::AppHandle;

use super::install::installed_content;
use super::phone_graphics::phone_graphics;
use super::AndroidPlatform;
use crate::android;
use crate::commands::types::PhoneGraphics;
use crate::failure::{code, detail, Failure, Result};
use crate::log_line;
use crate::platform::{AutoStart, Play, PlayCheck};
use crate::system_check::{self, GraphicsCheck};
use crate::AppState;

fn has_content(app: &AppHandle) -> bool {
    installed_content(app).is_some_and(|c| c.has_base)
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

    // No game package to probe: the phone's declared Vulkan answers, and the game checks the real device when it
    // starts. A first run, or another GPU or screen, writes the preset to the game's settings.
    async fn graphics(&self, app: &AppHandle, state: &AppState, _again: bool) -> (Option<GraphicsCheck>, Option<PhoneGraphics>) {
        let device = android::device_graphics(app);
        let phone = phone_graphics(app, state, device.as_ref(), true);
        let graphics = android::declared_vulkan(app).map(|declared| system_check::check_android(declared, device.as_ref()));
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
