use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::record::{Mark, Record};
use crate::failure::Result;
use crate::log_line;
use crate::species::{self, SpeciesStore};
use crate::verify::sha256_file;

/// A species folder's files, as one hash.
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

/// What to do with one species of a package, from what was written before (`mark`), the hash of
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

/// Puts each species of `staged` (its id and folder) with the player's. A folder the player
/// installed, changed or removed is left as it is, and one turned off stays off.
pub fn install(data: &Path, staged: &[(String, PathBuf)], retired: &Path, record: &mut Record) -> Result<()> {
    let store = SpeciesStore::new(data);
    let _changes = species::changes();
    for (id, root) in staged {
        let target = store.folder().join(id);
        let new = hash_of(root)?;
        let found = if target.exists() { Some(hash_of(&target)?) } else { None };
        let todo = step(record.species.get(id), found, &new);
        let mark = match todo {
            Step::Keep(mark) => {
                match mark {
                    Mark::Theirs => log_line!("own content: {id} is the player's own, left as it is"),
                    Mark::Removed => log_line!("own content: the player removed {id}, it stays out"),
                    _ => {}
                }
                mark
            }
            Step::Finish { added } => {
                if added {
                    store.turn_on(id)?;
                }
                Mark::Installed(new)
            }
            Step::Add | Step::Replace(_) => {
                let from = if let Step::Replace(old) = todo { Some(old) } else { None };
                let added = from.is_none();
                record.species.insert(id.clone(), Mark::Installing { from, to: new.clone() });
                record.write(data)?;
                swap(root, &target, retired)?;
                if added {
                    store.turn_on(id)?;
                }
                Mark::Installed(new)
            }
        };
        record.species.insert(id.clone(), mark);
        record.write(data)?;
    }
    Ok(())
}

/// Moves `new` to `target`; the folder that was there goes to `retired` first and is then removed.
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
    let _ = fs::remove_dir_all(retired);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_done_with_a_species() {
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
}
