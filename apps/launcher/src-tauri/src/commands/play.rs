use std::path::Path;

use tauri::{AppHandle, State};

use crate::failure::{code, Failure, Result};
use crate::platform::{self, Play, PlayCheck};
use crate::system_check::PLAY_BYTES;
use crate::AppState;

enum Ready {
    Start,
    AlreadyRunning,
}

fn preflight(platform: &platform::Current, app: &AppHandle, state: &AppState, data: &Path) -> Result<Ready> {
    for check in <platform::Current as Play>::PLAY_CHECKS {
        match check {
            PlayCheck::Running if state.game_is_running() => return Ok(Ready::AlreadyRunning),
            // A task writing the game's files: the game must not start over it.
            PlayCheck::Busy if state.is_busy() => return Err(Failure::busy()),
            PlayCheck::Game if !platform.has_game(data) => return Err(Failure::new(code::NO_GAME, "")),
            PlayCheck::Content => {
                if let Some(missing) = platform.content_missing(app, data) {
                    return Err(missing);
                }
            }
            PlayCheck::Space => state.require_space(PLAY_BYTES)?,
            PlayCheck::Running | PlayCheck::Busy | PlayCheck::Game => {}
        }
    }
    Ok(Ready::Start)
}

// The launcher hides while the game runs and shows again when it ends, with the end of the game's log when it failed.
pub async fn start(app: &AppHandle, state: &AppState) -> Result<()> {
    let platform = platform::current();
    match preflight(&platform, app, state, &state.data_folder())? {
        Ready::AlreadyRunning => Ok(()),
        Ready::Start => platform.play(app, state).await,
    }
}

#[tauri::command]
pub async fn play(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    start(&app, &state).await
}
