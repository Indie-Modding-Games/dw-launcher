use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::constants::{LOGS_ZIP, SHARE_KEEP, ZIP_EXTENSION};
use super::list::pick;
use crate::android::contract::SHARE_FOLDER;
use crate::failure::{code, Failure, Result};
use crate::layout::LOGS_FOLDER;

pub fn zip_report(reports: &Path, cache: &Path, name: Option<&str>) -> Result<(String, PathBuf)> {
    let (name, folder) = pick(reports, name)?;
    let target = share_target(cache, &name)?;
    write_zip_atomically(&target, |writer, options| add_folder(writer, &folder, &name, options))?;
    Ok((name, target))
}

pub fn zip_logs(logs: &Path, cache: &Path) -> Result<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(logs)
        .map(|entries| entries.flatten().filter(|e| e.file_type().is_ok_and(|k| k.is_file())).map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    if files.is_empty() {
        return Err(Failure::new(code::NO_LOGS, ""));
    }
    let target = share_target(cache, LOGS_ZIP)?;
    write_zip_atomically(&target, |writer, options| {
        for file in &files {
            let entry = format!("{LOGS_FOLDER}/{}", file.file_name().unwrap_or_default().to_string_lossy());
            add_file(writer, file, entry, options)?;
        }
        Ok(())
    })?;
    Ok(target)
}

pub fn clear_shared(cache: &Path) {
    prune_share_folder(&cache.join(SHARE_FOLDER), SystemTime::now(), SHARE_KEEP);
}

// A name of its own each time (`<name>.<unix millis>.zip`), so a share still being read is never overwritten.
fn share_target(cache: &Path, name: &str) -> Result<PathBuf> {
    let share = cache.join(SHARE_FOLDER);
    fs::create_dir_all(&share)?;
    prune_share_folder(&share, SystemTime::now(), SHARE_KEEP);
    Ok(share.join(format!("{name}.{}.{ZIP_EXTENSION}", unix_millis())))
}

fn unix_millis() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

fn write_zip_atomically(target: &Path, entries: impl FnOnce(&mut ZipWriter<File>, SimpleFileOptions) -> Result<()>) -> Result<()> {
    let written = (|| {
        let mut writer = ZipWriter::new(File::create(target)?);
        entries(&mut writer, SimpleFileOptions::default().compression_method(CompressionMethod::Deflated))?;
        writer.finish().map_err(zip_failure)?;
        Ok(())
    })();
    if written.is_err() {
        let _ = fs::remove_file(target);
    }
    written
}

fn add_folder(writer: &mut ZipWriter<File>, folder: &Path, prefix: &str, options: SimpleFileOptions) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(folder)?.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let entry_name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            add_folder(writer, &entry.path(), &entry_name, options)?;
        } else if kind.is_file() {
            add_file(writer, &entry.path(), entry_name, options)?;
        }
    }
    Ok(())
}

fn add_file(writer: &mut ZipWriter<File>, file: &Path, entry: String, options: SimpleFileOptions) -> Result<()> {
    writer.start_file(entry, options).map_err(zip_failure)?;
    io::copy(&mut File::open(file)?, writer)?;
    Ok(())
}

fn zip_failure(error: zip::result::ZipError) -> Failure {
    Failure::io(error.to_string())
}

// The folder only ever holds the zips written here: a folder or a link in it is not ours and is removed, never followed.
fn prune_share_folder(share: &Path, now: SystemTime, keep: Duration) {
    let Ok(entries) = fs::read_dir(share) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_file() {
            let age = entry.metadata().and_then(|m| m.modified()).ok().and_then(|at| now.duration_since(at).ok());
            // A time that cannot be read, or that is in the future, counts as new: it is kept until it can be judged.
            if age.is_some_and(|age| age >= keep) {
                let _ = fs::remove_file(&path);
            }
        } else if kind.is_dir() {
            let _ = fs::remove_dir_all(&path);
        } else {
            let _ = fs::remove_file(&path);
        }
    }
}
