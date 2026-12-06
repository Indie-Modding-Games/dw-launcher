use std::path::Path;

use tauri::AppHandle;

use super::app_env::{files_dir, game_available};
use super::contract::command;
use super::plugin::run;
use super::types::LaunchArgs;
use crate::failure::{code, detail, Failure, Result};
use crate::game_flags::GameFlags;
use crate::launch::{self, GraphicsFlags};
use crate::store::Game;

pub fn bundled_game() -> Option<Game> {
    Some(Game {
        dir: files_dir()?,
        version: env!("CARGO_PKG_VERSION").to_string(),
        commit: String::new(),
        extractor_version: None,
    })
}

pub fn play(app: &AppHandle, game: &Game, data: &Path, own_data_folder: bool, graphics: GraphicsFlags, extra: &[String]) -> Result<()> {
    if !game_available() {
        return Err(Failure::new(code::GAME_UNAVAILABLE, ""));
    }
    let command = launch::command(game, data, own_data_folder, graphics, &GameFlags::every(), extra);
    let args: Vec<String> = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
    start_game(app, &args)
}

fn start_game(app: &AppHandle, args: &[String]) -> Result<()> {
    let started = run::<serde_json::Value>(app, command::LAUNCH_GAME, LaunchArgs { args }).unwrap_or_else(|| Err(detail::NO_PLUGIN.into()));
    started.map(|_| ()).map_err(|error| Failure::new(code::GAME_FAILED, error))
}
