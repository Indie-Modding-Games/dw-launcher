use std::path::{Path, PathBuf};

use super::direct_storage::DirectStorage;
use super::fs_ops::{exists, files_of, has_files, link_copy, remove_tree, rename};
use super::journal::recover;
use super::moves::Moves;
use super::packs_records::previous_packs_usable;
use super::types::{Area, PacksApplied};
use crate::failure::{code, detail, Failure, Result};
use crate::layout::{PACKS_SWAP_FOLDER, PREVIOUS_PACKS_FOLDER, PREVIOUS_PACKS_NEW_FOLDER, PREVIOUS_PACKS_OLD_FOLDER};

impl DirectStorage {
    fn previous_packs_folder(&self) -> PathBuf {
        self.files.join(PREVIOUS_PACKS_FOLDER)
    }

    fn snapshot_folder(&self) -> PathBuf {
        self.files.join(PREVIOUS_PACKS_NEW_FOLDER)
    }

    pub fn has_previous_packs(&self) -> bool {
        self.previous_packs_folder().is_dir()
    }

    pub(super) fn snapshot_packs(&self) -> Result<Option<PathBuf>> {
        let packs = self.area_folder(Area::Packs);
        let snapshot = self.snapshot_folder();
        remove_tree(&snapshot);
        if !has_files(&packs)? {
            return Ok(None);
        }
        link_copy(&packs, &snapshot)?;
        Ok(Some(snapshot))
    }

    pub(super) fn drop_snapshot(&self) {
        remove_tree(&self.snapshot_folder());
    }

    // Called only after the journal's commit: a death before it would have the next start put the old packs back while
    // the previous set already was a copy of them.
    pub(super) fn keep_previous_packs(&self, snapshot: Option<PathBuf>) {
        let previous = self.previous_packs_folder();
        remove_tree(&previous);
        let Some(snapshot) = snapshot else { return };
        if let Err(failure) = rename(&snapshot, &previous) {
            crate::log_line!("the previous packs could not be kept: {failure}");
            remove_tree(&snapshot);
        }
    }

    pub fn rollback_packs(&self) -> Result<()> {
        self.refuse_while_game_runs()?;
        recover(&self.files)?;
        let previous = self.previous_packs_folder();
        if !has_files(&previous)? {
            return Err(Failure::new(code::NO_PREVIOUS, ""));
        }
        let swap = self.files.join(PACKS_SWAP_FOLDER);
        link_copy(&previous, &swap)?;
        let mut moves = Moves::begin(&self.files).inspect_err(|_| remove_tree(&swap))?;
        match swap_in(&mut moves, &swap, &self.area_folder(Area::Packs), &previous) {
            Ok(away) => {
                let committed = moves.commit();
                self.settle_rollback(committed, moves, &away)
            }
            Err(failure) => {
                remove_tree(&swap);
                Err(moves.abort(failure, Area::Packs))
            }
        }
    }

    fn settle_rollback(&self, committed: Result<()>, moves: Moves, away: &Path) -> Result<()> {
        if let Err(failure) = committed {
            return Err(moves.abort(failure, Area::Packs));
        }
        self.keep_rolled_back_from(away);
        moves.finish();
        Ok(())
    }

    // The old previous set goes aside before the new one comes in, so there is never a moment without one.
    fn keep_rolled_back_from(&self, away: &Path) {
        if !exists(away) {
            return;
        }
        let previous = self.previous_packs_folder();
        let aside = self.files.join(PREVIOUS_PACKS_OLD_FOLDER);
        remove_tree(&aside);
        let old_aside = match move_if_there(&previous, &aside) {
            Ok(moved) => moved,
            Err(failure) => {
                crate::log_line!("the previous packs could not be moved aside, the set rolled back from is not kept: {failure}");
                return;
            }
        };
        if let Err(failure) = rename(away, &previous) {
            crate::log_line!("the set rolled back from could not be kept as the previous one: {failure}");
            if old_aside {
                let _ = rename(&aside, &previous);
            }
        }
        remove_tree(&aside);
    }

    pub fn drop_unusable_previous_packs(&self, record: Option<&PacksApplied>) -> bool {
        // An unknown build (the plugin did not answer) proves nothing: the set stays, a later start will know.
        if self.game_version.is_none() || !self.has_previous_packs() || previous_packs_usable(true, record, self.game_version.as_deref()) {
            return false;
        }
        crate::log_line!("the previous packs belong to another game build and are removed");
        remove_tree(&self.previous_packs_folder());
        true
    }
}

fn swap_in(moves: &mut Moves, swap: &Path, packs: &Path, previous: &Path) -> Result<PathBuf> {
    let away = moves.vacate(packs)?;
    rename(swap, packs)?;
    if files_of(packs)? != files_of(previous)? {
        return Err(Failure::io(detail::RESTORED_PACKS_DIFFER));
    }
    Ok(away)
}

fn move_if_there(from: &Path, to: &Path) -> Result<bool> {
    if !exists(from) {
        return Ok(false);
    }
    rename(from, to)?;
    Ok(true)
}

#[cfg(test)]
#[path = "tests/packs_rollback.rs"]
mod tests;
