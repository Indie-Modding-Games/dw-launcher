use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::constants::ORPHAN_FOLDERS;
use super::content_storage::ContentStorage;
use super::fs_ops::{exists, files_of, remove_tree, sha256_file};
use super::game_lock::game_running;
use super::journal::recover;
use super::moves::Moves;
use super::place::place;
use super::types::{Area, InstalledContent};
use crate::content;
use crate::failure::{code, detail, Failure, Result};
use crate::layout;

pub struct DirectStorage {
    pub(super) files: PathBuf,
    pub(super) game_version: Option<String>,
}

impl DirectStorage {
    pub fn new(files: PathBuf, game_version: Option<String>) -> DirectStorage {
        DirectStorage { files, game_version }
    }

    pub(super) fn area_folder(&self, area: Area) -> PathBuf {
        self.files.join(area.name())
    }

    pub(super) fn refuse_while_game_runs(&self) -> Result<()> {
        if game_running(&self.files) {
            return Err(Failure::game_running());
        }
        Ok(())
    }

    pub fn tidy(&self) {
        if let Err(failure) = recover(&self.files) {
            crate::log_line!("the interrupted write could not be undone, the retired folder is kept: {failure}");
        }
        for folder in ORPHAN_FOLDERS {
            remove_tree(&self.files.join(folder));
        }
        remove_tree(&layout::unpacked_disc(&self.files));
    }
}

impl ContentStorage for DirectStorage {
    fn installed(&self) -> Option<InstalledContent> {
        let content = self.area_folder(Area::Content);
        Some(InstalledContent {
            has_base: content::has_base_pack(&content),
            has_cards: content::has_card_pack(&content),
            record: content::read_record(&content),
        })
    }

    fn write(&self, area: Area, folder: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(u64, u64)) -> Result<()> {
        self.refuse_while_game_runs()?;
        recover(&self.files)?;
        let files = files_of(folder)?;
        if files.is_empty() {
            return Err(Failure::io(detail::NOTHING_TO_WRITE));
        }
        let total = 2 * files.iter().map(|(_, size)| size).sum::<u64>();
        let mut done = 0u64;
        let mut tick = |bytes: u64| {
            done += bytes;
            progress(done, total);
        };
        let hashes = hash_files(folder, &files, cancel, &mut tick)?;
        let target = self.area_folder(area);
        fs::create_dir_all(&target)?;
        let snapshot = if area == Area::Packs { self.snapshot_packs()? } else { None };
        let mut moves = Moves::begin(&self.files).inspect_err(|_| self.drop_snapshot())?;
        let outcome = place(folder, &target, area, &mut moves)
            .and_then(|()| verify_hashes(&target, &hashes, cancel, &mut tick))
            .and_then(|()| moves.commit());
        match outcome {
            Ok(()) => {
                if area == Area::Packs {
                    self.keep_previous_packs(snapshot);
                }
                moves.finish();
                remove_tree(folder);
                Ok(())
            }
            Err(failure) => {
                self.drop_snapshot();
                Err(moves.abort(failure, area))
            }
        }
    }

    fn delete_content(&self) -> Result<()> {
        self.refuse_while_game_runs()?;
        let content = self.area_folder(Area::Content);
        if !exists(&content) {
            return Ok(());
        }
        let mut moves = Moves::begin(&self.files)?;
        moves.retire_as(&content, Area::Content.name())?;
        moves.commit()?;
        moves.finish();
        Ok(())
    }

    fn game_version(&self) -> Option<String> {
        self.game_version.clone()
    }
}

fn hash_files(folder: &Path, files: &[(String, u64)], cancel: &AtomicBool, tick: &mut dyn FnMut(u64)) -> Result<BTreeMap<String, String>> {
    files.iter().map(|(relative, _)| Ok((relative.clone(), sha256_file(&folder.join(relative), cancel, tick)?))).collect()
}

fn verify_hashes(target: &Path, hashes: &BTreeMap<String, String>, cancel: &AtomicBool, tick: &mut dyn FnMut(u64)) -> Result<()> {
    for (relative, hash) in hashes {
        if sha256_file(&target.join(relative), cancel, tick)? != *hash {
            return Err(Failure::new(code::IO, format!("hash-mismatch: {relative}")));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/direct_storage.rs"]
mod tests;
