use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::record::{Mark, Record};
use crate::expansions::{expansions_folder, ExpansionStore};
use crate::failure::Result;
use crate::log_line;
use crate::species::{self, species_folder, SpeciesStore};
use crate::verify::sha256_file;

/// A folder's files, as one hash.
pub fn hash_of(folder: &Path) -> Result<String> {
    let mut lines = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let inner = path.strip_prefix(folder).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            lines.push(format!("{inner}\0{}\n", sha256_file(&path)?));
        }
    }
    lines.sort();
    let hash = lines.iter().fold(Sha256::new(), |hash, line| hash.chain_update(line)).finalize();
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[derive(Debug, PartialEq)]
enum Step {
    /// Nothing is there.
    Add,
    /// Ours is there, as it was installed.
    Replace(String),
    /// Ours is there already, from an install that stopped halfway: of one that was new, or not.
    Finish { added: bool },
    Keep(Mark),
}

/// What to do with one folder of a package, from what was written before (`mark`), the hash of
/// the folder that is there now (`found`) and the package's (`new`).
fn step(mark: Option<&Mark>, found: Option<String>, new: &str) -> Step {
    match (mark, found) {
        (None | Some(Mark::Installing { from: None, .. }), None) => Step::Add,
        (Some(Mark::Installing { .. }), None) => Step::Replace(String::new()),
        (Some(_), None) => Step::Keep(Mark::Removed),
        (Some(Mark::Installed(ours)), Some(now)) if now == *ours && now == new => Step::Keep(Mark::Installed(now)),
        (Some(Mark::Installed(ours)), Some(now)) if now == *ours => Step::Replace(now),
        (Some(Mark::Installing { from, to }), Some(now)) if now == *to && now == new => Step::Finish { added: from.is_none() },
        (Some(Mark::Installing { from, to }), Some(now)) if now == *to || Some(&now) == from.as_ref() => Step::Replace(now),
        (_, Some(_)) => Step::Keep(Mark::Theirs),
    }
}

/// Where the folders of a package go: with the player's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Species,
    Expansions,
}

impl Place {
    fn folder(self, data: &Path) -> PathBuf {
        match self {
            Self::Species => species_folder(data),
            Self::Expansions => expansions_folder(data),
        }
    }

    fn turn_on(self, data: &Path, id: &str) -> Result<()> {
        match self {
            Self::Species => SpeciesStore::new(data).turn_on(id),
            Self::Expansions => ExpansionStore::new(data).turn_on(id),
        }
    }

    fn marks(self, record: &mut Record) -> &mut BTreeMap<String, Mark> {
        match self {
            Self::Species => &mut record.species,
            Self::Expansions => &mut record.expansions,
        }
    }
}

/// One checked folder of a package, and what is in its place now.
pub struct Staged {
    id: String,
    root: PathBuf,
    new: String,
    found: Option<String>,
}

impl Staged {
    /// Reads every file of both folders.
    pub fn read(data: &Path, place: Place, id: String, root: PathBuf) -> Result<Self> {
        let target = place.folder(data).join(&id);
        let found = if target.exists() { Some(hash_of(&target)?) } else { None };
        Ok(Self { new: hash_of(&root)?, found, id, root })
    }
}

/// Puts each folder of `staged` with the player's. One the player installed, changed or removed is
/// left as it is, and one turned off stays off. What is replaced goes to `retired`.
pub fn install(data: &Path, place: Place, staged: &[Staged], retired: &Path, record: &mut Record) -> Result<()> {
    let _changes = species::changes();
    for Staged { id, root, new, found } in staged {
        let target = place.folder(data).join(id);
        let found = found.clone().filter(|_| target.exists());
        let todo = step(place.marks(record).get(id), found, new);
        let mark = match todo {
            Step::Keep(mark) => {
                tell(id, &mark);
                mark
            }
            Step::Finish { added } => {
                if added {
                    place.turn_on(data, id)?;
                }
                Mark::Installed(new.clone())
            }
            Step::Add | Step::Replace(_) => {
                let from = if let Step::Replace(old) = todo { Some(old) } else { None };
                let added = from.is_none();
                place.marks(record).insert(id.clone(), Mark::Installing { from, to: new.clone() });
                record.write(data)?;
                swap(root, &target, &retired.join(id))?;
                if added {
                    place.turn_on(data, id)?;
                }
                Mark::Installed(new.clone())
            }
        };
        place.marks(record).insert(id.clone(), mark);
        record.write(data)?;
    }
    Ok(())
}

fn tell(id: &str, mark: &Mark) {
    match mark {
        Mark::Theirs => log_line!("own content: {id} is the player's own, left as it is"),
        Mark::Removed => log_line!("own content: the player removed {id}, it stays out"),
        _ => {}
    }
}

/// The mark of a folder that no package will change, whatever it brings. `is_ours`: whether its
/// files have this hash.
fn decided(mark: Option<&Mark>, there: bool, is_ours: impl FnOnce(&str) -> bool) -> Option<Mark> {
    match (mark, there) {
        (Some(Mark::Installed(ours)), true) if !is_ours(ours) => Some(Mark::Theirs),
        (None | Some(Mark::Theirs | Mark::Removed), true) => Some(Mark::Theirs),
        (Some(Mark::Theirs | Mark::Removed | Mark::Installed(_)), false) => Some(Mark::Removed),
        _ => None,
    }
}

/// Whether the player's decisions leave nothing to do for these expansions: then nothing is
/// downloaded.
pub fn all_decided(data: &Path, ids: &[String], record: &mut Record) -> bool {
    let folder = Place::Expansions.folder(data);
    let mark_of = |id: &String| {
        let target = folder.join(id);
        decided(record.expansions.get(id), target.exists(), |ours| hash_of(&target).is_ok_and(|now| now == ours))
    };
    let marks: Option<Vec<Mark>> = ids.iter().map(mark_of).collect();
    let Some(marks) = marks.filter(|marks| !marks.is_empty()) else { return false };
    for (id, mark) in ids.iter().zip(marks) {
        if record.expansions.get(id) != Some(&mark) {
            tell(id, &mark);
            record.expansions.insert(id.clone(), mark);
        }
    }
    true
}

/// Moves `new` to `target`; the folder that was there goes to `retired`, for the caller to remove.
pub fn swap(new: &Path, target: &Path, retired: &Path) -> Result<()> {
    let _ = fs::remove_dir_all(retired);
    for parent in [target.parent(), retired.parent()].into_iter().flatten() {
        fs::create_dir_all(parent)?;
    }
    let replaced = target.exists();
    if replaced {
        fs::rename(target, retired)?;
    }
    if let Err(error) = fs::rename(new, target) {
        if replaced {
            let _ = fs::rename(retired, target);
        }
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_done_with_a_folder() {
        let some = |hash: &str| Some(hash.to_string());
        let installed = Mark::Installed("old".into());
        let halfway = |from: Option<&str>| Mark::Installing { from: from.map(str::to_string), to: "new".into() };
        assert_eq!(step(None, None, "new"), Step::Add);
        assert_eq!(step(None, some("new"), "new"), Step::Keep(Mark::Theirs));
        assert_eq!(step(Some(&installed), some("old"), "new"), Step::Replace("old".into()));
        assert_eq!(step(Some(&installed), some("old"), "old"), Step::Keep(installed.clone()));
        assert_eq!(step(Some(&installed), some("edited"), "new"), Step::Keep(Mark::Theirs));
        assert_eq!(step(Some(&installed), None, "new"), Step::Keep(Mark::Removed));
        assert_eq!(step(Some(&Mark::Removed), None, "new"), Step::Keep(Mark::Removed));
        assert_eq!(step(Some(&Mark::Removed), some("x"), "new"), Step::Keep(Mark::Theirs));
        assert_eq!(step(Some(&Mark::Theirs), None, "new"), Step::Keep(Mark::Removed));
        // Stopped while it was being installed.
        assert_eq!(step(Some(&halfway(None)), None, "new"), Step::Add);
        assert_eq!(step(Some(&halfway(None)), some("new"), "new"), Step::Finish { added: true });
        assert_eq!(step(Some(&halfway(Some("old"))), some("new"), "new"), Step::Finish { added: false });
        assert_eq!(step(Some(&halfway(Some("old"))), some("old"), "new"), Step::Replace("old".into()));
        assert_eq!(step(Some(&halfway(Some("old"))), None, "new"), Step::Replace(String::new()));
        assert_eq!(step(Some(&halfway(None)), some("new"), "newer"), Step::Replace("new".into()));
        assert_eq!(step(Some(&halfway(None)), some("x"), "new"), Step::Keep(Mark::Theirs));
    }

    #[test]
    fn what_the_player_decided_needs_no_download() {
        let installed = Mark::Installed("old".into());
        let halfway = Mark::Installing { from: None, to: "new".into() };
        let mark = |mark: Option<&Mark>, there: bool| decided(mark, there, |ours| ours == "old");
        assert_eq!(mark(None, true), Some(Mark::Theirs));
        assert_eq!(mark(Some(&installed), false), Some(Mark::Removed));
        assert_eq!(mark(Some(&Mark::Installed("edited".into())), true), Some(Mark::Theirs));
        assert_eq!(mark(Some(&Mark::Removed), true), Some(Mark::Theirs));
        assert_eq!(mark(Some(&Mark::Theirs), false), Some(Mark::Removed));
        for (known, there) in [(None, false), (Some(&installed), true), (Some(&halfway), false), (Some(&halfway), true)] {
            assert_eq!(mark(known, there), None, "{known:?} {there}");
        }
    }
}
