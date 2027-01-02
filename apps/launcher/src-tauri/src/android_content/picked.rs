use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::constants::{COPY_SHARE, CUE_EXTENSION, PICKED_FALLBACK_NAME, UNKNOWN_EXTENSION};
use crate::chunked_io;
use crate::disc::{ARCHIVE_EXTENSIONS, IMAGE_EXTENSIONS};
use crate::failure::{code, stop_if_cancelled, Failure, Result};

pub fn picked_extension(name: &str) -> Result<String> {
    let extension = Path::new(name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match extension.as_str() {
        e if IMAGE_EXTENSIONS.contains(&e) || ARCHIVE_EXTENSIONS.contains(&e) => Ok(extension),
        "" => Err(Failure::new(code::UNSUPPORTED_FORMAT, UNKNOWN_EXTENSION)),
        _ => Err(Failure::new(code::UNSUPPORTED_FORMAT, extension)),
    }
}

pub(super) fn picked_file_name(name: &str) -> String {
    Path::new(name).file_name().map_or_else(|| PICKED_FALLBACK_NAME.to_string(), |n| n.to_string_lossy().into_owned())
}

/// How much of the bar the copy takes: all of it unless something has to be unpacked afterwards.
pub fn copy_share<'a>(names: impl IntoIterator<Item = &'a str>) -> u64 {
    let archive = |name: &str| picked_extension(name).is_ok_and(|e| ARCHIVE_EXTENSIONS.contains(&e.as_str()));
    if names.into_iter().any(archive) {
        COPY_SHARE
    } else {
        100
    }
}

pub(super) fn choose_image(copies: &[PathBuf]) -> Option<&PathBuf> {
    let cue = |copy: &&PathBuf| copy.extension().is_some_and(|e| e.eq_ignore_ascii_case(CUE_EXTENSION));
    copies.iter().rev().find(cue).or(copies.first())
}

pub fn copy_picked(
    mut source: impl Read,
    total: u64,
    destination: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<()> {
    let copied = (|| -> Result<()> {
        let mut out = chunked_io::create_file(destination)?;
        let mut done = 0u64;
        chunked_io::copy_chunks(&mut source, &mut out, |chunk| {
            stop_if_cancelled(cancel)?;
            done += chunk.len() as u64;
            progress(done, total);
            Ok(())
        })?;
        out.sync_all()?;
        Ok(())
    })();
    if copied.is_err() {
        let _ = fs::remove_file(destination);
    }
    copied
}

pub fn share(done: u64, total: u64, from: u64, to: u64) -> f64 {
    if total == 0 {
        return from as f64;
    }
    from as f64 + (done.min(total) as f64 * (to - from) as f64 / total as f64)
}

#[cfg(test)]
#[path = "tests/picked.rs"]
mod tests;
