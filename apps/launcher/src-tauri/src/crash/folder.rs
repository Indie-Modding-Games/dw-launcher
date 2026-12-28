use std::fs;
use std::path::{Path, PathBuf};

use super::Report;
use crate::launch;
use crate::log::logs_folder;

const REPORT_FILE: &str = "report.json";
const SENT_FILE: &str = "sent";
/// Older ones are deleted: each holds a whole game log.
const KEPT: usize = 10;

fn root(data: &Path) -> PathBuf {
    logs_folder(data).join("crashes")
}

// Oldest first: the name starts with the date.
fn folders(data: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(root(data)).into_iter().flatten().flatten();
    let mut found: Vec<PathBuf> = entries.map(|entry| entry.path()).filter(|path| path.join(REPORT_FILE).is_file()).collect();
    found.sort();
    found
}

/// Writes the report, or writes it again when it learned more, with a copy of the game's log that the next games do not
/// overwrite.
pub fn record(data: &Path, report: &Report) {
    let known = folders(data).into_iter().find(|folder| folder.to_string_lossy().ends_with(&format!("-{}", report.code)));
    let folder = known.unwrap_or_else(|| {
        let stamp = time::OffsetDateTime::now_utc().format(&time::macros::format_description!("[year][month][day]-[hour][minute][second]")).unwrap_or_default();
        root(data).join(format!("{stamp}-{}", report.code))
    });
    if fs::create_dir_all(&folder).is_err() {
        return;
    }
    let log = folder.join("game.log");
    if !log.exists() {
        let _ = fs::copy(launch::game_log(data), log);
    }
    let _ = crate::store::write_atomically(&folder.join(REPORT_FILE), &serde_json::to_vec_pretty(report).expect("a report serializes"));
    let all = folders(data);
    for old in &all[..all.len().saturating_sub(KEPT)] {
        let _ = fs::remove_dir_all(old);
    }
}

/// The reports the server has not taken yet, oldest first.
pub fn pending(data: &Path) -> Vec<(PathBuf, Report)> {
    let read = |folder: PathBuf| {
        let report = serde_json::from_slice(&fs::read(folder.join(REPORT_FILE)).ok()?).ok()?;
        Some((folder, report))
    };
    folders(data).into_iter().filter(|folder| !folder.join(SENT_FILE).exists()).filter_map(read).collect()
}

pub fn mark_sent(folder: &Path) {
    let _ = fs::write(folder.join(SENT_FILE), "");
}
