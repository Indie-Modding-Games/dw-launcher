use tauri::AppHandle;

use super::contract::command;
use super::plugin::{plugin_call, run};
use super::{Environment, GameApp};
use crate::failure::Result;

pub fn game_app(app: &AppHandle) -> GameApp {
    match run(app, command::GAME_INFO, ()) {
        Some(Ok(info)) => info,
        Some(Err(error)) => {
            crate::log_line!("the game's app could not be looked up: {error}");
            GameApp::default()
        }
        None => GameApp::default(),
    }
}

pub fn environment(app: &AppHandle) -> Result<Environment> {
    plugin_call(app, command::ENVIRONMENT, ())
}
