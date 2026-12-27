use std::path::PathBuf;
use std::sync::atomic::Ordering;

use super::AppState;
use crate::failure::{code, Failure, Result};
use crate::game_settings;
use crate::layout;
use crate::log_line;
use crate::settings::{self, Settings};
use crate::system_check;

impl AppState {
    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn data_folder(&self) -> PathBuf {
        self.settings.lock().unwrap().data_folder()
    }

    pub fn change_settings(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        let mut settings = self.settings.lock().unwrap();
        change(&mut settings);
        settings.save()
    }

    pub fn game_is_running(&self) -> bool {
        self.game_running.load(Ordering::SeqCst)
    }

    pub fn is_busy(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
    }

    pub fn refuse_while_game_runs(&self) -> Result<()> {
        if self.game_is_running() {
            return Err(Failure::game_running());
        }
        Ok(())
    }

    pub fn game_settings_file(&self) -> PathBuf {
        layout::game_settings(&settings::game_data_folder())
    }

    /// Never while the game runs: it saves this file.
    pub fn write_game_settings(&self, values: &[(&str, String)]) -> Result<()> {
        self.refuse_while_game_runs()?;
        game_settings::write_file(&self.game_settings_file(), values)
    }

    pub fn require_space(&self, needed: u64) -> Result<()> {
        let data = self.data_folder();
        let free = system_check::free_bytes(&data);
        if system_check::enough(free, needed) {
            return Ok(());
        }
        log_line!("not enough space in {}: {free:?} free, {needed} needed", data.display());
        Err(Failure::new(code::NO_SPACE, data.display().to_string()))
    }
}
