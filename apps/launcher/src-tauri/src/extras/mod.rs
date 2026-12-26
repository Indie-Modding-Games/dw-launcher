//! The team's own content (docs/launcher.md, "Own content"): encrypted packages of a private
//! repository, read through the gateway and installed without asking. Packs live in
//! `<data>/extras/packs/<id>/`; species and expansions go with the player's,
//! in `<data>/species/` and `<data>/expansions/`.

mod envelope;
mod folders;
mod key;
mod manifest;
mod record;
mod sync;

use std::path::{Path, PathBuf};

use crate::expansions::{expansions_folder, Parts};
use crate::failure::Result;

pub use envelope::open;
pub use key::{ContentKey, KEY_ENV};
pub use manifest::{ContentManifest, Kind, Package, CONTENT_MANIFEST_ASSET};
pub use record::{Mark, Record};
pub use sync::{sync, Outcome, Sync};

/// The name the content repository has on the gateway; its real one is not known here.
pub const CONTENT_REPOSITORY: &str = "own/content";
pub const EXTRAS_FOLDER: &str = "extras";
const PACKS_FOLDER: &str = "packs";
const DOWNLOADS_FOLDER: &str = "downloads";
const STAGING_FOLDER: &str = "staging";

pub fn extras_folder(data: &Path) -> PathBuf {
    data.join(EXTRAS_FOLDER)
}

fn packs_folder(data: &Path) -> PathBuf {
    extras_folder(data).join(PACKS_FOLDER)
}

/// The installed packs the game `version` can use, as --mods takes them. None: any version.
pub fn mounted(data: &Path, version: Option<&str>) -> Vec<PathBuf> {
    let record = Record::read(data);
    let usable = record.packages.iter().filter(|(_, package)| version.is_none_or(|v| manifest::reaches(v, &package.min_game)));
    usable.map(|(id, _)| packs_folder(data).join(id)).filter(|folder| folder.join(crate::expansions::PACK_FILE).is_file()).collect()
}

/// The packs that came as part of an expansion of ours: part → main.
pub fn parts(data: &Path) -> Parts {
    let record = Record::read(data);
    let ours = |id: &String| matches!(record.expansions.get(id), Some(Mark::Installed(_)));
    let mut parts = Parts::new();
    for (main, package) in record.packages.iter().filter(|(main, _)| ours(main)) {
        parts.extend(package.packs.iter().filter(|part| *part != main && ours(part)).map(|part| (part.clone(), main.clone())));
    }
    parts
}

fn removed(data: &Path, record: &Record) -> Vec<String> {
    let gone = |(id, mark): &(&String, &Mark)| matches!(mark, Mark::Installed(_) | Mark::Removed) && !expansions_folder(data).join(id).exists();
    record.expansions.iter().filter(gone).map(|(id, _)| id.clone()).collect()
}

/// Whether the player removed an expansion of ours.
pub fn has_removed(data: &Path) -> bool {
    !removed(data, &Record::read(data)).is_empty()
}

/// Forgets that the player removed expansions of ours: the next sync brings them again.
pub fn forget_removed(data: &Path) -> Result<()> {
    let mut record = Record::read(data);
    for id in removed(data, &record) {
        record.expansions.remove(&id);
        record.packages.retain(|_, package| !package.packs.contains(&id));
    }
    record.write(data)
}
