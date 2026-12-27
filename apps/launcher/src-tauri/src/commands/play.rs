use std::path::Path;

use tauri::{AppHandle, State};

use super::game_interface;
use crate::failure::{code, Failure, Result};
use crate::games::{self, GameId};
use crate::platform::{self, Install, Play, PlayCheck};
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
// The Games page picks which game: the card expansion is the same program in its own mode.
pub async fn start(app: &AppHandle, state: &AppState, game: GameId) -> Result<()> {
    let platform = platform::current();
    let data = state.data_folder();
    let _gate = state.play_gate.lock().await;
    match preflight(&platform, app, state, &data)? {
        Ready::AlreadyRunning => Ok(()),
        Ready::Start => {
            let installed = platform.installed(app, &data);
            let picks = games::start_args(game, &installed)?;
            game_interface::preset(state, &installed);
            platform.play(app, state, &picks).await
        }
    }
}

#[tauri::command]
pub async fn play(app: AppHandle, state: State<'_, AppState>, game: Option<GameId>) -> Result<()> {
    start(&app, &state, game.unwrap_or_default()).await
}
