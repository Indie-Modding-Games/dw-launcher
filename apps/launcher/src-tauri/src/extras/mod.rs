//! The team's own content (docs/launcher.md, "Own content"): encrypted packages of a private
//! repository, read through the gateway and installed without asking. Packs live in
//! `<data>/extras/packs/<id>/`; species go with the player's in `<data>/species/`.

mod envelope;
mod key;
mod manifest;
mod record;
mod species;
mod sync;

use std::path::{Path, PathBuf};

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
