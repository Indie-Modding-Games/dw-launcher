use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use crate::failure::{code, stop_if_cancelled, Failure, Result};
use crate::log_line;

pub const PARTIAL_FOLDER: &str = "content.partial";
pub const BASE_PACK: &str = "base";
/// The base pack as an install leaves it, cooked into one archive; a base folder hides it.
pub const BASE_ARCHIVE: &str = "base.pak";
/// The card game's pack, read from the player's card-game disc (dwx extract names it so).
pub const CARD_PACK: &str = "duel_base";
pub const CARD_ARCHIVE: &str = "duel_base.pak";
/// Where convert() cooks a loose base pack; outside content/, since it holds a pack with the same
/// id, and kept after a stop so the next try finds dwx's work.
pub const CONVERT_FOLDER: &str = "content.convert";
const COOK_PAK: &str = "cook-pak";
/// dwx cook-pak cooks in <archive>.cook beside the archive.
const COOKED_SUFFIX: &str = ".cook";
/// A replaced pack is renamed to this in the work folder, in one step, before it is removed.
const RETIRED_SUFFIX: &str = ".retired";
/// The share of the install's percent that the extraction takes; the cook into base.pak, most of
/// the time, takes the rest.
const EXTRACT_SHARE: u8 = 20;
const PACK_EXTENSION: &str = "pak";
pub const INSTALL_RECORD: &str = "install.yaml";

mod record;
pub use record::*;
mod dwx;
pub use dwx::*;
mod packs;
use packs::*;
#[cfg(test)]
mod tests;

pub fn content_folder(data: &Path) -> PathBuf {
    data.join(crate::layout::CONTENT_FOLDER)
}

/// Whether the content has the base pack: the archive an install leaves, or a loose folder.
pub fn has_base_pack(content: &Path) -> bool {
    content.join(BASE_ARCHIVE).is_file() || has_loose_base(content)
}

/// Whether the content has the card game's pack, as the game finds packs: its folder or its archive. This is the one
/// check of the card disc the launcher makes (the Games page's tile, the card mode's start).
pub fn has_card_pack(content: &Path) -> bool {
    content.join(CARD_ARCHIVE).is_file() || content.join(CARD_PACK).join("pack.yaml").is_file()
}

/// Whether the content has the pack a disc of that game installs.
pub fn has_pack_of(content: &Path, game: DiscGame) -> bool {
    match game {
        DiscGame::Base => has_base_pack(content),
        DiscGame::Cards => has_card_pack(content),
    }
}

/// Whether the base pack is a loose folder, as dwx extract writes it (an install from before
/// base.pak, or a game whose dwx cannot cook one).
pub fn has_loose_base(content: &Path) -> bool {
    content.join(BASE_PACK).join("pack.yaml").is_file()
}

/// Extracts the disc into the data folder's content: dwx writes the partial folder and cooks its
/// pack into an archive there (base.pak, or duel_base.pak for the card-game disc; a dwx that cannot
/// leaves it loose), then each pack replaces the installed one of the same name. The first game's
/// disc also writes the record. Anything else in content/ stays.
#[allow(clippy::too_many_arguments, reason = "one call per platform, each with its own folders")]
pub fn extract(
    dwx: &Path,
    image: &Path,
    game: DiscGame,
    recorded_image: &Path,
    extractor_version: Option<i32>,
    data: &Path,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(Progress),
) -> Result<()> {
    let content = content_folder(data);
    let partial = data.join(PARTIAL_FOLDER);
    let _ = fs::remove_dir_all(&partial);
    fs::create_dir_all(&partial)?;
    let cooks = dwx_cooks_archives(dwx);
    let (pack, archive_name) = game.pack();
    log_line!("extracting {} into {} ({archive_name}: {cooks})", image.display(), partial.display());
    let extract_share = if cooks { EXTRACT_SHARE } else { 100 };
    let mut command = Command::new(dwx);
    command.arg("extract").arg("--out").arg(partial.join(pack)).arg("--progress").arg(image);
    let outcome = run_lines(command, cancel, |line| {
        if let Some(progress) = parse_progress(line) {
            on_progress(Progress { percent: scaled(progress.percent, 0, extract_share), step: progress.step });
        }
    });
    let finish = || -> Result<()> {
        let (exit, lines) = outcome?;
        if exit != Some(0) {
            log_dwx_output(exit, &lines);
            return Err(Failure::new(code::EXTRACT_FAILED, dwx_error(&lines)));
        }
        if cooks {
            let archive = partial.join(archive_name);
            cook_pak(dwx, &partial.join(pack), &archive, cancel, code::EXTRACT_FAILED, |progress| {
                on_progress(Progress { percent: scaled(progress.percent, EXTRACT_SHARE, 100), step: progress.step });
            })?;
            let _ = fs::remove_dir_all(partial.join(pack));
            let _ = fs::remove_dir_all(with_suffix(&archive, COOKED_SUFFIX));
        }
        install_packs(&partial, &content)?;
        if !has_pack_of(&content, game) {
            log_dwx_output(exit, &lines);
            return Err(Failure::new(code::EXTRACT_FAILED, dwx_error(&lines)));
        }
        // The record speaks of the first game's disc, the one the launcher reads again after an update.
        if game != DiscGame::Base {
            return Ok(());
        }
        // dwx writes the version it was built with; a package always says which one that is.
        let version = extractor_version.unwrap_or_default();
        write_record(&content, &InstallRecord { extractor_version: version, image: recorded_path(recorded_image) })
    };
    let result = finish();
    let _ = fs::remove_dir_all(&partial);
    match &result {
        Ok(()) => log_line!("the disc is installed in {}", content.display()),
        Err(failure) => log_line!("the disc was not installed: {failure}"),
    }
    result
}

/// What the record says the disc was: its absolute path, or (Android, where a picked disc has no path) the
/// `content://` address the file picker gave, kept as it is.
fn recorded_path(picked: &Path) -> PathBuf {
    if picked.to_string_lossy().contains("://") {
        return picked.to_path_buf();
    }
    std::path::absolute(picked).unwrap_or_else(|_| picked.to_path_buf())
}

/// Removes the installed content (the base pack, `ui_original/`, the record and anything else in `content/`): the
/// folder is renamed away in one step, so the game never sees half of it, and then deleted. Nothing to remove is
/// not an error. The launcher's own work folders and everything outside `content/` stay.
pub fn remove_installed(data: &Path) -> Result<()> {
    let content = content_folder(data);
    if !content.exists() {
        return Ok(());
    }
    let retired = data.join(format!("{}{RETIRED_SUFFIX}", crate::layout::CONTENT_FOLDER));
    let _ = fs::remove_dir_all(&retired);
    fs::rename(&content, &retired).map_err(|e| Failure::new(code::IO, format!("{}: {e}", content.display())))?;
    fs::remove_dir_all(&retired)?;
    log_line!("the installed content was removed");
    Ok(())
}

/// A step's percent as a share of the whole job, from `from` to `to`.
fn scaled(percent: u8, from: u8, to: u8) -> u8 {
    from + (u16::from(percent.min(100)) * u16::from(to - from) / 100) as u8
}

/// What convert() did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conversion {
    /// The loose base pack is now base.pak.
    Converted,
    /// There was no loose base pack (or only one a developer keeps beside base.pak).
    NothingToDo,
    /// The game's dwx cannot cook an archive: the base pack stays loose, and the game plays it.
    Unsupported,
}

/// Cooks a loose base pack (an install from before base.pak) into content/base.pak, without
/// reading the disc again. dwx cook-pak works in CONVERT_FOLDER; once it checked the archive, the
/// archive moves into content/ and only then the loose folder goes (renamed away in one step), so
/// a stop at any point leaves content/ with a whole base pack: the loose one until the archive is
/// in place, then the archive. A failed or stopped conversion keeps the loose folder. With nothing
/// to convert, removes what an earlier conversion left.
pub fn convert(dwx: &Path, data: &Path, cancel: &AtomicBool, on_progress: impl FnMut(Progress)) -> Result<Conversion> {
    let content = content_folder(data);
    let work = data.join(CONVERT_FOLDER);
    let installed = content.join(BASE_ARCHIVE);
    if has_loose_base(&content) && installed.is_file() && work.is_dir() {
        // A conversion that stopped after the archive was in place: the loose folder still goes.
        retire(&content.join(BASE_PACK), &work).map_err(|f| Failure::new(code::CONVERT_FAILED, f.detail))?;
    }
    if !has_loose_base(&content) || installed.is_file() {
        let _ = fs::remove_dir_all(&work);
        return Ok(Conversion::NothingToDo);
    }
    if !dwx_cooks_archives(dwx) {
        log_line!("the game's dwx cannot cook base.pak: the base pack stays loose");
        return Ok(Conversion::Unsupported);
    }
    fs::create_dir_all(&work)?;
    let archive = work.join(BASE_ARCHIVE);
    cook_pak(dwx, &content.join(BASE_PACK), &archive, cancel, code::CONVERT_FAILED, on_progress)?;
    fs::rename(&archive, &installed).map_err(|e| Failure::new(code::CONVERT_FAILED, format!("{}: {e}", installed.display())))?;
    retire(&content.join(BASE_PACK), &work).map_err(|f| Failure::new(code::CONVERT_FAILED, f.detail))?;
    let _ = fs::remove_dir_all(&work);
    log_line!("the base pack is now {}", installed.display());
    Ok(Conversion::Converted)
}

