use serde::Serialize;
use tauri::{AppHandle, State};

use crate::events;
use crate::extras::{self, Outcome, Sync};
use crate::failure::Result;
use crate::log_line;
use crate::platform::{self, Install};
use crate::state::public_key;
use crate::AppState;

/// What the page redraws: the packages that changed.
#[derive(Serialize, Default)]
pub struct Extras {
    installed: Vec<String>,
    /// Something waits for the game to end.
    waiting: bool,
}

// Never an error for the page: with no connection, no gateway or no room it is tried again at the next check.
// `asked`: the player pressed a button for it, so it does not matter that automatic updates are off.
#[tauri::command]
pub async fn sync_extras(app: AppHandle, state: State<'_, AppState>, asked: bool) -> Result<Extras> {
    if !asked && !state.settings().auto_update_game {
        return Ok(Extras::default());
    }
    let Ok(_only) = state.extras.try_lock() else { return Ok(Extras::default()) };
    let outcome = sync(&app, &state).await;
    events::emit_extras(&app, 0, 0);
    match outcome {
        Ok(Outcome { installed, waiting }) => Ok(Extras { installed, waiting }),
        Err(failure) => {
            log_line!("own content: not now: {failure}");
            Ok(Extras::default())
        }
    }
}

async fn sync(app: &AppHandle, state: &AppState) -> Result<Outcome> {
    let (Some(content_key), Some(signing_key)) = (state.content_key.as_ref(), public_key(app)) else { return Ok(Outcome::default()) };
    let (platform, data) = (platform::current(), state.data_folder());
    let Some(game_version) = platform.game_version(app, &data) else { return Ok(Outcome::default()) };
    let client = state.content_client()?;
    let asked = Sync {
        client: &client,
        channel: state.channel(),
        data: &data,
        signing_key: &signing_key,
        content_key,
        game_version: &game_version,
        has_cards: platform.installed(app, &data).cards_installed,
    };
    let enter = || state.play_gate.try_lock().ok().filter(|_| !state.game_is_running());
    let mut told = None;
    let progress = |done: u64, total: u64| {
        let percent = done * 100 / total.max(1);
        if told.replace(percent) != Some(percent) {
            events::emit_extras(app, done, total);
        }
    };
    extras::sync(&asked, enter, progress).await
}
