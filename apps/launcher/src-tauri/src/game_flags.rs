//! The options a game takes from the launcher: the game lists them on --launcher-flags
//! (apps/game/src/options.hpp, LauncherFlags), so the launcher passes a newer option only to a game
//! that takes it. An older game refuses the question and gets none of the newer options.

use std::time::Duration;

use semver::Version;

use crate::log_line;
use crate::program_answer;
use crate::store::Game;

pub const LAUNCHER_FLAGS_FLAG: &str = "--launcher-flags";
const HEADER: &str = "dwe-launcher-flags 1";
const TIMEOUT: Duration = Duration::from_secs(10);

/// What a game said it takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameFlags {
    every: bool,
    names: Vec<String>,
}

impl GameFlags {
    /// A development build or the game bundled with the launcher: the same sources, every option.
    pub fn every() -> Self {
        Self { every: true, names: Vec::new() }
    }

    /// The game's answer; nothing taken when it is not one.
    pub fn parse(text: &str) -> Self {
        let mut lines = text.lines().map(str::trim_end);
        if lines.next() != Some(HEADER) {
            return Self::default();
        }
        Self { every: false, names: lines.filter(|line| !line.is_empty()).map(str::to_string).collect() }
    }

    pub fn takes(&self, flag: &str) -> bool {
        self.every || self.names.iter().any(|name| name == flag)
    }
}

/// Asks the installed game; a development build ("dev", not a version) is not asked.
pub fn ask(game: &Game) -> GameFlags {
    if Version::parse(&game.version).is_err() {
        return GameFlags::every();
    }
    let command = program_answer::command(&game.game_program(), &[LAUNCHER_FLAGS_FLAG]);
    match program_answer::ask(command, TIMEOUT) {
        Ok(answer) if answer.status.success() => GameFlags::parse(&answer.output),
        _ => {
            log_line!("the game {} does not list its options: the newer ones stay off", game.version);
            GameFlags::default()
        }
    }
}

#[cfg(test)]
mod tests;
