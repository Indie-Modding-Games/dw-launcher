//! What stays when the game breaks: a folder per failure under logs/crashes, and its report for the team's server
//! (apps/crash-reports). A session file says that a game is running; found at the next start, the computer went off.

mod folder;
mod scrub;
mod send;
mod session;
mod system;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use serde::{Deserialize, Serialize};

use crate::launch::{self, ExitReason};
use crate::log::logs_folder;
use crate::log_line;

pub use folder::{pending, record};
pub use send::{new_player, send_pending, server};
pub use session::Session;

/// The file where the game writes what it is doing every few seconds; an older game ignores the variable.
pub const BLACK_BOX_ENV: &str = "DWE_BLACK_BOX";
const LOG_LINES: usize = 400;
const BLACK_BOX_LINES: usize = 24;

pub fn black_box(data: &Path) -> PathBuf {
    logs_folder(data).join("black-box.log")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Exit,
    PcOff,
}

/// The fields of apps/crash-reports/README.md.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub code: String,
    pub player: String,
    pub kind: Kind,
    pub reason: String,
    pub exit: String,
    pub cause: String,
    pub game: String,
    pub launcher: String,
    pub os: String,
    pub gpu: String,
    pub driver: String,
    pub place: String,
    pub seconds: i64,
    pub system: String,
    pub log: String,
}

/// What the page tells the player about a failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub code: String,
    pub kind: Kind,
    /// The player has not said yet whether reports may be sent.
    pub asks: bool,
}

/// No notice when nothing can be sent: the code would tell nobody anything.
pub fn notice(report: &Report, choice: Option<bool>) -> Option<Notice> {
    (server().is_some() && choice != Some(false)).then(|| Notice { code: report.code.clone(), kind: report.kind, asks: choice.is_none() })
}

/// How a game ended, in the words of a report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ending {
    pub reason: String,
    pub exit: String,
    pub cause: String,
    pub system: String,
}

#[cfg(unix)]
fn signal(status: ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}
#[cfg(not(unix))]
fn signal(_status: ExitStatus) -> Option<i32> {
    None
}

/// None when somebody closed the game from outside (a shutdown, the terminal): nothing broke.
pub fn ending(status: ExitStatus, reason: Option<ExitReason>) -> Option<Ending> {
    const INTERRUPTED: i32 = 2;
    const TERMINATED: i32 = 15;
    let exit = match (status.code(), signal(status)) {
        (_, Some(INTERRUPTED | TERMINATED)) => return None,
        (Some(code), _) if code < 0 => format!("0x{code:08X}"),
        (Some(code), _) => code.to_string(),
        (None, Some(signal)) => format!("signal {signal}"),
        (None, None) => "unknown".into(),
    };
    let reason = match reason {
        Some(ExitReason::DeviceLost) => "device-lost",
        Some(ExitReason::WindowsHang) => "windows-hang",
        Some(ExitReason::GraphicsStart) => "graphics-start",
        None => "crash",
    };
    Some(Ending { reason: reason.into(), exit, ..Ending::default() })
}

/// The last thing the game complained about, near its end.
fn cause_in(log: &[String]) -> String {
    const NEAR_THE_END: usize = 40;
    const MARKS: [&str; 3] = ["[error] ", "what():", "terminate called"];
    let near = log.iter().rev().take(NEAR_THE_END);
    near.filter_map(|line| MARKS.iter().find_map(|mark| line.split_once(mark))).map(|(_, text)| text.trim().to_string()).next().unwrap_or_default()
}

/// `map=` of the black box's last line.
fn place_in(black_box: &[String]) -> String {
    let last = black_box.last().map(String::as_str).unwrap_or_default();
    last.split_whitespace().find_map(|word| word.strip_prefix("map=")).unwrap_or_default().to_string()
}

fn lines_of(path: &Path, count: usize) -> Vec<String> {
    let text = std::fs::read(path).unwrap_or_default();
    // A file that was being written when the power went ends in zeros.
    let text = String::from_utf8_lossy(&text).replace('\0', "");
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(count)..].iter().map(|line| line.to_string()).collect()
}

pub fn report(data: &Path, session: &Session, kind: Kind, ending: Ending, player: &str, seconds: i64) -> Report {
    let log = lines_of(&launch::game_log(data), LOG_LINES);
    let black_box = lines_of(&black_box(data), BLACK_BOX_LINES);
    let clean = |text: &str| scrub::scrub(text, data);
    let system = [black_box.join("\n"), ending.system].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n\n");
    Report {
        code: send::new_code(),
        player: player.to_string(),
        kind,
        reason: ending.reason,
        exit: ending.exit,
        cause: clean(&if ending.cause.is_empty() { cause_in(&log) } else { ending.cause }),
        game: session.game.clone(),
        launcher: env!("CARGO_PKG_VERSION").into(),
        os: session.os.clone(),
        gpu: session.gpu.clone(),
        driver: session.driver.clone(),
        place: place_in(&black_box),
        seconds,
        system: clean(&system),
        log: clean(&log.join("\n")),
    }
}

/// Looks for a session that never ended. Only a computer that started again since then, and that did not shut down in
/// order, is a failure; anything else is the player closing things.
pub fn recover(data: &Path, player: &str) -> Option<Report> {
    let session = Session::left(data)?;
    let started_again = system::started_again_since(session.started);
    if !started_again && system::is_running(session.pid) {
        return None;
    }
    Session::end(data);
    if !started_again {
        return None;
    }
    let ending = system::unclean_end(session.started)?;
    let report = report(data, &session, Kind::PcOff, ending, player, 0);
    log_line!("the computer went off while the game ran: report {}", report.code);
    record(data, &report);
    Some(report)
}

/// Windows writes which module failed a moment after the game ends: better than the log's last line.
pub fn complete(data: &Path, report: &mut Report) {
    if let Some(cause) = system::faulting_module(report.seconds) {
        report.cause = cause;
        record(data, report);
    }
}
