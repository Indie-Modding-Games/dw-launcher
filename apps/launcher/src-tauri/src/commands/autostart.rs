use std::future::Future;
use std::sync::atomic::Ordering;
use std::time::Instant;

use tauri::{AppHandle, State};

use super::play::start;
use super::status_of;
use super::types::{AutoStartOutcome, Status};
use crate::autostart::{self, Downloaded, Event, Found, Opening, Plan, Step, CANCEL_POLL, MIN_SCREEN, SEARCH_TIMEOUT};
use crate::events;
use crate::failure::{code, Result};
use crate::games::GameId;
use crate::log_line;
use crate::platform::{self, AutoStart, PhoneGraphicsPreset, TeamPacks};
use crate::settings::Settings;
use crate::AppState;

// Mirrored into the game's settings.yaml so the game's own launcher screen agrees.
fn changed_option(app: &AppHandle, state: &AppState, change: impl FnOnce(&mut Settings)) -> Result<Status> {
    state.change_settings(change)?;
    platform::current().mirror_launcher_options(state);
    Ok(status_of(app, state))
}

#[tauri::command]
pub fn set_auto_start(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<Status> {
    changed_option(&app, &state, |settings| settings.android.auto_start = enabled)
}

#[tauri::command]
pub fn set_download_on_notice(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<Status> {
    changed_option(&app, &state, |settings| settings.android.download_on_notice = enabled)
}

fn cancelled(state: &AppState) -> bool {
    state.auto_start_cancelled.load(Ordering::SeqCst)
}

// For steps that only read: None when the player cancelled first.
async fn until_cancelled<F: Future>(state: &AppState, work: F) -> Option<F::Output> {
    let mut watch = tokio::time::interval(CANCEL_POLL);
    tokio::pin!(work);
    loop {
        tokio::select! {
            done = &mut work => return Some(done),
            _ = watch.tick() => if cancelled(state) { return None },
        }
    }
}

fn stopped() -> AutoStartOutcome {
    log_line!("automatic start: cancelled, staying in the launcher");
    AutoStartOutcome::Cancelled
}

async fn search(app: &AppHandle, state: &AppState) -> (Event, String) {
    let platform = platform::current();
    let look = tokio::time::timeout(SEARCH_TIMEOUT, platform.check_packs(app, state));
    let found = match until_cancelled(state, look).await {
        None => return (Event::Cancelled, String::new()),
        Some(Ok(Ok(info))) if info.available => Found::Newer,
        Some(Ok(Ok(_))) => Found::UpToDate,
        Some(Ok(Err(failure))) => return (Event::Found(Found::NoAnswer), failure.to_string()),
        Some(Err(_)) => Found::TimedOut,
    };
    (Event::Found(found), String::new())
}

// Not dropped when cancelled: it may be writing the game's packs, and stops by itself (state.cancel).
async fn download(app: &AppHandle, state: &AppState) -> (Event, String) {
    let result = match platform::current().update_packs(app, state).await {
        Ok(()) => Downloaded::Done,
        Err(failure) if failure.code == code::CANCELLED || cancelled(state) => Downloaded::Cancelled,
        Err(failure) => return (Event::Downloaded(Downloaded::Failed), failure.to_string()),
    };
    (Event::Downloaded(result), String::new())
}

// Once per opening of the app: looks for new team packs, downloads them and enters the game. No connection or any
// failure on the way still enters; auto_start_cancel leaves the player in the launcher.
#[tauri::command]
pub async fn auto_start(app: AppHandle, state: State<'_, AppState>) -> Result<AutoStartOutcome> {
    let platform = platform::current();
    let enabled = state.settings().android.auto_start;
    let opening = Opening {
        enabled,
        content_ready: platform.content_ready(&app),
        game_running: state.game_is_running(),
        busy: state.is_busy(),
        already_ran: state.auto_start_ran.load(Ordering::SeqCst),
        opened_by_game: enabled && platform.opened_by_game(&app),
    };
    let plan = autostart::plan(opening);
    // Returning from the game counts as having run: the launcher stays until the app is opened again.
    if plan.marks_ran() {
        state.auto_start_ran.store(true, Ordering::SeqCst);
    }
    if let Plan::Skip(reason) = plan {
        return Ok(AutoStartOutcome::Skipped(reason));
    }
    let began = Instant::now();
    let mut step = Step::FIRST;
    loop {
        // The loading screen is up from the first paint, so its Cancel may come before this command does.
        if cancelled(&state) {
            return Ok(stopped());
        }
        if step == Step::FIRST {
            log_line!("automatic start: looking for packs");
        }
        events::emit_autostart(&app, step);
        let (event, detail) = match step {
            Step::Search => search(&app, &state).await,
            Step::Download => download(&app, &state).await,
            Step::Enter => {
                let rest = MIN_SCREEN.saturating_sub(began.elapsed());
                if !rest.is_zero() && until_cancelled(&state, tokio::time::sleep(rest)).await.is_none() {
                    return Ok(stopped());
                }
                start(&app, &state, GameId::Base).await?;
                return Ok(AutoStartOutcome::Entered);
            }
        };
        let transition = step.next(event);
        if let Some(note) = transition.note {
            log_line!("automatic start: {}", note.line(&detail));
        }
        match transition.next {
            Some(next) => step = next,
            None => return Ok(stopped()),
        }
    }
}

// Stops the look for packs or the download and keeps the launcher.
#[tauri::command]
pub fn auto_start_cancel(state: State<'_, AppState>) {
    state.auto_start_cancelled.store(true, Ordering::SeqCst);
    state.cancel.store(true, Ordering::SeqCst);
}
