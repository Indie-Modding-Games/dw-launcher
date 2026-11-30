use super::*;

const READY: Opening = Opening { enabled: true, content_ready: true, game_running: false, busy: false, already_ran: false, opened_by_game: false };

#[test]
fn it_runs_only_when_the_player_turned_it_on_and_there_is_a_game_to_enter() {
    assert_eq!(plan(READY), Plan::Run);
    assert_eq!(plan(Opening { enabled: false, ..READY }), Plan::Skip(Skip::Off));
    assert_eq!(plan(Opening { content_ready: false, ..READY }), Plan::Skip(Skip::NoContent));
    assert_eq!(plan(Opening { game_running: true, ..READY }), Plan::Skip(Skip::GameRunning));
    assert_eq!(plan(Opening { busy: true, ..READY }), Plan::Skip(Skip::Busy));
}

#[test]
fn it_never_traps_the_player() {
    assert_eq!(plan(Opening { already_ran: true, ..READY }), Plan::Skip(Skip::AlreadyRan));
    assert_eq!(plan(Opening { opened_by_game: true, ..READY }), Plan::Skip(Skip::ReturnedFromGame));
    assert_eq!(plan(Opening { enabled: false, already_ran: true, opened_by_game: true, ..READY }), Plan::Skip(Skip::Off));
    assert_eq!(plan(Opening { already_ran: true, opened_by_game: true, game_running: true, ..READY }), Plan::Skip(Skip::AlreadyRan));
    assert_eq!(plan(Opening { busy: true, content_ready: false, ..READY }), Plan::Skip(Skip::Busy));
}

#[test]
fn running_or_returning_from_the_game_counts_as_having_run() {
    assert!(Plan::Run.marks_ran());
    assert!(Plan::Skip(Skip::ReturnedFromGame).marks_ran());
    for skip in [Skip::Off, Skip::NoContent, Skip::GameRunning, Skip::Busy, Skip::AlreadyRan] {
        assert!(!Plan::Skip(skip).marks_ran(), "{skip:?}");
    }
}

#[test]
fn without_a_network_it_enters_anyway() {
    assert_eq!(after_search(Found::Newer), Step::Download);
    assert_eq!(after_search(Found::UpToDate), Step::Enter);
    assert_eq!(after_search(Found::NoAnswer), Step::Enter);
    assert_eq!(after_search(Found::TimedOut), Step::Enter);
    assert_eq!(after_download(Downloaded::Done), Some(Step::Enter));
    assert_eq!(after_download(Downloaded::Failed), Some(Step::Enter));
}

#[test]
fn cancel_stops_at_the_launcher() {
    assert_eq!(after_download(Downloaded::Cancelled), None);
}

#[test]
fn download_on_notice_waits_for_the_player_s_switch_and_a_quiet_app() {
    assert!(download_on_notice(true, true, false, false));
    assert!(!download_on_notice(false, true, false, false));
    assert!(!download_on_notice(true, false, false, false));
    assert!(!download_on_notice(true, true, true, false));
    assert!(!download_on_notice(true, true, false, true));
}

fn walk(events: &[Event]) -> (Vec<Step>, Vec<Note>) {
    let (mut steps, mut notes) = (vec![Step::FIRST], Vec::new());
    for &event in events {
        let transition = steps.last().unwrap().next(event);
        notes.extend(transition.note);
        match transition.next {
            Some(step) => steps.push(step),
            None => break,
        }
    }
    (steps, notes)
}

#[test]
fn the_machine_walks_search_download_enter() {
    let (steps, notes) = walk(&[Event::Found(Found::Newer), Event::Downloaded(Downloaded::Done)]);
    assert_eq!((steps, notes), (vec![Step::Search, Step::Download, Step::Enter], vec![]));
    let (steps, notes) = walk(&[Event::Found(Found::UpToDate)]);
    assert_eq!((steps, notes), (vec![Step::Search, Step::Enter], vec![]));
}

#[test]
fn the_machine_enters_after_any_failure_and_says_why() {
    assert_eq!(walk(&[Event::Found(Found::NoAnswer)]), (vec![Step::Search, Step::Enter], vec![Note::NoAnswer]));
    assert_eq!(walk(&[Event::Found(Found::TimedOut)]), (vec![Step::Search, Step::Enter], vec![Note::TimedOut]));
    let failed = walk(&[Event::Found(Found::Newer), Event::Downloaded(Downloaded::Failed)]);
    assert_eq!(failed, (vec![Step::Search, Step::Download, Step::Enter], vec![Note::NotDownloaded]));
}

#[test]
fn the_machine_stops_on_cancel_at_any_step() {
    for step in [Step::Search, Step::Download, Step::Enter] {
        assert_eq!(step.next(Event::Cancelled), Transition { next: None, note: None }, "{step:?}");
    }
    let cancelled = Step::Download.next(Event::Downloaded(Downloaded::Cancelled));
    assert_eq!(cancelled, Transition { next: None, note: Some(Note::DownloadCancelled) });
}

#[test]
fn the_machine_stops_on_an_event_that_does_not_belong_to_the_step() {
    assert_eq!(Step::Search.next(Event::Downloaded(Downloaded::Done)).next, None);
    assert_eq!(Step::Download.next(Event::Found(Found::Newer)).next, None);
    assert_eq!(Step::Enter.next(Event::Found(Found::Newer)).next, None);
}

#[test]
fn the_notes_keep_the_log_lines() {
    assert_eq!(Note::NoAnswer.line("network: x"), "no answer (network: x), entering the game");
    assert_eq!(Note::TimedOut.line(""), "no answer in 10s, entering the game");
    assert_eq!(Note::NotDownloaded.line("no-space"), "the packs were not downloaded (no-space), entering the game");
    assert_eq!(Note::DownloadCancelled.line(""), "the download was cancelled");
}
