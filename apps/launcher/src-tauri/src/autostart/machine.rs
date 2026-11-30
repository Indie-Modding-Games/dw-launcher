use super::constants::SEARCH_TIMEOUT;
use super::rules::{after_download, after_search};
use super::{Downloaded, Event, Found, Note, Step, Transition};

impl Step {
    pub const FIRST: Step = Step::Search;

    pub fn next(self, event: Event) -> Transition {
        let next = match (self, event) {
            (Step::Search, Event::Found(found)) => Some(after_search(found)),
            (Step::Download, Event::Downloaded(result)) => after_download(result),
            _ => None,
        };
        Transition { next, note: event.note() }
    }
}

impl Event {
    fn note(self) -> Option<Note> {
        match self {
            Event::Found(Found::NoAnswer) => Some(Note::NoAnswer),
            Event::Found(Found::TimedOut) => Some(Note::TimedOut),
            Event::Downloaded(Downloaded::Failed) => Some(Note::NotDownloaded),
            Event::Downloaded(Downloaded::Cancelled) => Some(Note::DownloadCancelled),
            Event::Found(Found::Newer | Found::UpToDate) | Event::Downloaded(Downloaded::Done) | Event::Cancelled => None,
        }
    }
}

impl Note {
    pub fn line(self, detail: &str) -> String {
        match self {
            Note::NoAnswer => format!("no answer ({detail}), entering the game"),
            Note::TimedOut => format!("no answer in {}s, entering the game", SEARCH_TIMEOUT.as_secs()),
            Note::NotDownloaded => format!("the packs were not downloaded ({detail}), entering the game"),
            Note::DownloadCancelled => "the download was cancelled".to_string(),
        }
    }
}
