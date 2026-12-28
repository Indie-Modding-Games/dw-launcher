use serde::Serialize;

use crate::autostart::Step;
use crate::crash::Notice;
use crate::diagnosis::{Advice, Meanwhile};
use crate::graphics_step::GraphicsStep;
use crate::launch::ExitReason;
use crate::updates::Stage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Task {
    Unpack,
    Identify,
    Extract,
    Convert,
    Download,
    Verify,
    Install,
    Launcher,
}

impl From<Stage> for Task {
    fn from(stage: Stage) -> Self {
        match stage {
            Stage::Download => Task::Download,
            Stage::Verify => Task::Verify,
            Stage::Install => Task::Install,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct TaskEvent {
    pub task: Task,
    pub percent: Option<f64>,
    pub step: Option<String>,
    pub done: u64,
    pub total: u64,
}

/// The team's own content on its way: not a task, nothing waits for it. No total: it ended.
#[derive(Serialize, Clone)]
pub struct ExtrasEvent {
    pub done: u64,
    pub total: u64,
}

#[derive(Serialize, Clone)]
pub struct AutoStartEvent {
    pub step: Step,
}

#[derive(Serialize, Clone, Default)]
pub struct GameExit {
    pub code: Option<i32>,
    pub failed: bool,
    pub reason: Option<ExitReason>,
    pub offer_software: bool,
    pub offer_compatible: bool,
    pub next_step: Option<GraphicsStep>,
    pub log: Vec<String>,
    pub advice: Vec<Advice>,
    pub meanwhile: Option<Meanwhile>,
    pub report: String,
    pub crash: Option<Notice>,
}

impl GameExit {
    pub fn clean() -> Self {
        Self { code: Some(0), ..Self::default() }
    }
}
