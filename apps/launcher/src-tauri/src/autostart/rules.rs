use super::{Downloaded, Found, Opening, Plan, Skip, Step};

type SkipRule = (fn(&Opening) -> bool, Skip);

const SKIPS: [SkipRule; 6] = [
    (|o| !o.enabled, Skip::Off),
    (|o| o.already_ran, Skip::AlreadyRan),
    (|o| o.opened_by_game, Skip::ReturnedFromGame),
    (|o| o.game_running, Skip::GameRunning),
    (|o| o.busy, Skip::Busy),
    (|o| !o.content_ready, Skip::NoContent),
];

pub fn plan(opening: Opening) -> Plan {
    SKIPS.iter().find(|(applies, _)| applies(&opening)).map_or(Plan::Run, |&(_, skip)| Plan::Skip(skip))
}

impl Plan {
    pub fn marks_ran(self) -> bool {
        matches!(self, Plan::Run | Plan::Skip(Skip::ReturnedFromGame))
    }
}

pub fn after_search(found: Found) -> Step {
    match found {
        Found::Newer => Step::Download,
        Found::UpToDate | Found::NoAnswer | Found::TimedOut => Step::Enter,
    }
}

pub fn after_download(result: Downloaded) -> Option<Step> {
    match result {
        Downloaded::Done | Downloaded::Failed => Some(Step::Enter),
        Downloaded::Cancelled => None,
    }
}

pub fn download_on_notice(enabled: bool, newer: bool, game_running: bool, busy: bool) -> bool {
    enabled && newer && !game_running && !busy
}
