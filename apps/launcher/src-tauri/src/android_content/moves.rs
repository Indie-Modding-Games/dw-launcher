use std::fs;
use std::path::{Path, PathBuf};

use super::fs_ops::{exists, remove_tree, rename};
use super::journal::{recover, roll_back, Journal};
use super::types::{Area, Moved};
use crate::failure::{code, Failure, Result};
use crate::layout::{JOURNAL_FILE, RETIRED_FOLDER};

pub(super) struct Moves {
    journal: Journal,
    retired: PathBuf,
    moved: Vec<Moved>,
}

impl Moves {
    pub(super) fn begin(files: &Path) -> Result<Moves> {
        recover(files)?;
        let retired = files.join(RETIRED_FOLDER);
        fs::create_dir_all(&retired)?;
        let journal = Journal::create(&retired.join(JOURNAL_FILE), files, &retired)?;
        Ok(Moves::with(journal, retired))
    }

    pub(super) fn with(journal: Journal, retired: PathBuf) -> Moves {
        Moves { journal, retired, moved: Vec::new() }
    }

    #[cfg(test)]
    pub(super) fn moved(&self) -> &[Moved] {
        &self.moved
    }

    pub(super) fn numbered(&self, prefix: &str) -> String {
        format!("{prefix}{}", self.moved.len())
    }

    pub(super) fn vacate(&mut self, entry: &Path) -> Result<PathBuf> {
        let away = self.retired.join(self.numbered(""));
        if exists(entry) {
            self.retire(entry, &away)?;
        } else {
            self.journal.record(None, entry)?;
            self.moved.push(Moved { away: None, entry: entry.to_path_buf() });
        }
        Ok(away)
    }

    pub(super) fn retire_as(&mut self, entry: &Path, name: &str) -> Result<()> {
        let away = self.retired.join(name);
        self.retire(entry, &away)
    }

    fn retire(&mut self, entry: &Path, away: &Path) -> Result<()> {
        self.journal.record(Some(away), entry)?;
        rename(entry, away)?;
        self.moved.push(Moved { away: Some(away.to_path_buf()), entry: entry.to_path_buf() });
        Ok(())
    }

    pub(super) fn commit(&mut self) -> Result<()> {
        self.journal.commit()
    }

    pub(super) fn finish(self) {
        remove_tree(&self.retired);
    }

    // The retired entries are the only copy of the old ones: the folder goes only when all of them are back.
    pub(super) fn abort(self, failure: Failure, area: Area) -> Failure {
        if roll_back(&self.moved) {
            remove_tree(&self.retired);
            return failure;
        }
        crate::log_line!("the rollback did not put everything back, the retired folder is kept: {failure}");
        Failure::new(code::IO, format!("rollback incomplete, old {} kept in {RETIRED_FOLDER}: {failure}", area.name()))
    }
}
