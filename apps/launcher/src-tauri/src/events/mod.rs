use tauri::{AppHandle, Emitter};

use crate::autostart::Step;
use crate::updates::Stage;

mod names;
mod types;

pub use names::*;
pub use types::*;

pub fn emit_task(app: &AppHandle, task: Task, percent: Option<f64>, step: Option<String>, done: u64, total: u64) {
    let _ = app.emit(TASK_EVENT, TaskEvent { task, percent, step, done, total });
}

pub fn emit_stage(app: &AppHandle, stage: Stage, done: u64, total: u64) {
    let percent = (total > 0 && stage == Stage::Download).then(|| done as f64 * 100.0 / total as f64);
    emit_task(app, stage.into(), percent, None, done, total);
}

pub fn emit_autostart(app: &AppHandle, step: Step) {
    let _ = app.emit(AUTOSTART_EVENT, AutoStartEvent { step });
}

pub fn emit_extras(app: &AppHandle, done: u64, total: u64) {
    let _ = app.emit(EXTRAS_EVENT, ExtrasEvent { done, total });
}

pub fn emit_game_exited(app: &AppHandle, exit: GameExit) {
    let _ = app.emit(GAME_EXITED_EVENT, exit);
}
