use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::chunked_io;
use crate::content::INSTALL_RECORD;
use crate::failure::{code, stop_if_cancelled, Failure, Result};

pub(super) fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

pub(super) fn files_of(folder: &Path) -> Result<Vec<(String, u64)>> {
    fn walk(base: &Path, at: &Path, out: &mut Vec<(String, u64)>) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(at)?.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                walk(base, &entry.path(), out)?;
            } else if kind.is_file() {
                let relative = entry.path().strip_prefix(base).expect("under the base").to_string_lossy().replace('\\', "/");
                out.push((relative, entry.metadata()?.len()));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(folder, folder, &mut files)?;
    files.sort_by_key(|(name, _)| name == INSTALL_RECORD);
    Ok(files)
}

pub(super) fn has_files(folder: &Path) -> Result<bool> {
    Ok(folder.is_dir() && !files_of(folder)?.is_empty())
}

// Hard links are safe because nothing writes into a file in place: files are only ever replaced by a rename.
fn link_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)?.flatten() {
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            link_tree(&entry.path(), &target)?;
        } else if kind.is_file() && fs::hard_link(entry.path(), &target).is_err() {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

pub(super) fn link_copy(from: &Path, to: &Path) -> Result<()> {
    remove_tree(to);
    link_tree(from, to).inspect_err(|_| remove_tree(to))
}

// symlink_metadata, not metadata: a link is removed itself, never followed into another folder.
pub(super) fn remove_tree(path: &Path) {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => {
            let _ = fs::remove_dir_all(path);
        }
        Ok(_) => {
            let _ = fs::remove_file(path);
        }
        Err(_) => {}
    }
}

pub(super) fn rename(from: &Path, to: &Path) -> Result<()> {
    fs::rename(from, to).map_err(|e| Failure::new(code::IO, format!("{} to {}: {e}", from.display(), to.display())))
}

pub(super) fn sha256_file(path: &Path, cancel: &AtomicBool, bytes: &mut dyn FnMut(u64)) -> Result<String> {
    chunked_io::sha256_hex(&mut fs::File::open(path)?, |chunk| {
        stop_if_cancelled(cancel)?;
        bytes(chunk.len() as u64);
        Ok(())
    })
}

#[cfg(test)]
#[path = "tests/fs_ops.rs"]
mod tests;
