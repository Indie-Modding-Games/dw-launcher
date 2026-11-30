use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Step {
    Search,
    Download,
    Enter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    pub enabled: bool,
    pub content_ready: bool,
    pub game_running: bool,
    pub busy: bool,
    pub already_ran: bool,
    pub opened_by_game: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Skip {
    Off,
    NoContent,
    GameRunning,
    Busy,
    AlreadyRan,
    ReturnedFromGame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Run,
    Skip(Skip),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Newer,
    UpToDate,
    NoAnswer,
    TimedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Downloaded {
    Done,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Found(Found),
    Downloaded(Downloaded),
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    NoAnswer,
    TimedOut,
    NotDownloaded,
    DownloadCancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub next: Option<Step>,
    pub note: Option<Note>,
}
