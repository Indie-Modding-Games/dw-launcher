use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::constants::{JOURNAL_COMMITTED, JOURNAL_NONE};
use super::fs_ops::{exists, remove_tree};
use super::types::Moved;
use crate::failure::{code, detail, Failure, Result};
use crate::layout::{JOURNAL_FILE, RETIRED_FOLDER};

pub(super) struct Journal {
    file: fs::File,
    files: PathBuf,
    retired: PathBuf,
}

impl Journal {
    pub(super) fn create(path: &Path, files: &Path, retired: &Path) -> Result<Journal> {
        let file = fs::File::create(path)?;
        file.sync_all()?;
        Ok(Journal { file, files: files.to_path_buf(), retired: retired.to_path_buf() })
    }

    // Written and synced before the move it names: a process that dies leaves the list of moves it may have made.
    pub(super) fn record(&mut self, away: Option<&Path>, entry: &Path) -> Result<()> {
        let relative = |path: &Path, base: &Path| path.strip_prefix(base).map(|p| p.to_string_lossy().replace('\\', "/")).ok();
        let away = match away {
            Some(away) => relative(away, &self.retired),
            None => Some(JOURNAL_NONE.to_string()),
        };
        let (Some(away), Some(entry)) = (away, relative(entry, &self.files)) else {
            return Err(Failure::io(detail::MOVE_OUTSIDE_GAME_FOLDERS));
        };
        if [&away, &entry].iter().any(|text| text.contains(['\t', '\n'])) {
            return Err(Failure::new(code::IO, format!("a name the journal cannot hold: {entry}")));
        }
        self.append(&format!("{away}\t{entry}"))
    }

    pub(super) fn commit(&mut self) -> Result<()> {
        self.append(JOURNAL_COMMITTED)
    }

    fn append(&mut self, line: &str) -> Result<()> {
        self.file.write_all(format!("{line}\n").as_bytes())?;
        self.file.sync_all()?;
        Ok(())
    }
}

pub(super) fn recover(files: &Path) -> Result<()> {
    let retired = files.join(RETIRED_FOLDER);
    if !exists(&retired) {
        return Ok(());
    }
    let text = fs::read_to_string(retired.join(JOURNAL_FILE)).unwrap_or_default();
    let moved = uncommitted_moves(&text, files, &retired);
    if !roll_back(&moved) {
        return Err(Failure::io(detail::OLD_CONTENT_NOT_RESTORED));
    }
    remove_tree(&retired);
    Ok(())
}

fn uncommitted_moves(text: &str, files: &Path, retired: &Path) -> Vec<Moved> {
    // A line without its newline was cut off while it was written: its move was not made.
    let complete = text.rfind('\n').map_or("", |end| &text[..=end]);
    if complete.lines().any(|line| line == JOURNAL_COMMITTED) {
        return Vec::new();
    }
    complete
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(away, entry)| Moved { away: (away != JOURNAL_NONE).then(|| retired.join(away)), entry: files.join(entry) })
        .collect()
}

// Newest first. An entry whose retired copy is missing was never moved (the process died between the journal line and
// the rename), so it is still the old one and stays.
pub(super) fn roll_back(moved: &[Moved]) -> bool {
    let mut all_back = true;
    for Moved { away, entry } in moved.iter().rev() {
        match away {
            Some(away) if !exists(away) => {}
            Some(away) => {
                remove_tree(entry);
                if fs::rename(away, entry).is_err() {
                    all_back = false;
                }
            }
            None => remove_tree(entry),
        }
    }
    all_back
}

#[cfg(test)]
#[path = "tests/journal.rs"]
mod tests;
