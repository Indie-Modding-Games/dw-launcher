//! The player's expansions (apps/docs/modding/expansions.md): content packs installed in
//! `<data>/expansions/<id>/`, mounted with --mods in the order of load_order.yaml.

mod catalog;
mod zip_import;

use std::fs;
use std::path::{Path, PathBuf};

pub use catalog::Expansion;

use crate::failure::{code, Failure, Result};
use crate::safe_zip;
use crate::species::LoadOrder;

pub const EXPANSIONS_FOLDER: &str = "expansions";
pub const PACK_FILE: &str = "pack.yaml";
const MAX_PACK_ID: usize = 64;

pub fn expansions_folder(data: &Path) -> PathBuf {
    data.join(EXPANSIONS_FOLDER)
}

/// 1 to 64 lowercase letters, digits and `_` (the game's pack id).
pub fn is_pack_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_PACK_ID && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub struct ExpansionStore {
    folder: PathBuf,
}

impl ExpansionStore {
    pub fn new(data: &Path) -> Self {
        Self { folder: expansions_folder(data) }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    fn expansion(&self, id: &str) -> Result<PathBuf> {
        let folder = self.folder.join(id);
        if is_pack_id(id) && fs::symlink_metadata(&folder).is_ok_and(|m| m.is_dir()) {
            Ok(folder)
        } else {
            Err(Failure::new(code::EXPANSION_NOT_FOUND, id.to_string()))
        }
    }

    /// Installs a package, replacing the expansion of its id; a new one stays off until the player
    /// turns it on, a replaced one keeps its place.
    pub fn install(&self, package: &Path) -> Result<String> {
        safe_zip::install_staged(&self.folder, |staging| zip_import::stage(package, staging))
    }

    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        self.expansion(id)?;
        self.load_order().enable(id, enabled)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        fs::remove_dir_all(self.expansion(id)?)?;
        self.load_order().forget(id)
    }

    pub fn move_by(&self, id: &str, step: isize) -> Result<()> {
        self.expansion(id)?;
        self.load_order().move_by(id, step)
    }

    pub fn list(&self, language: &str) -> Vec<Expansion> {
        catalog::list(&self.folder, &self.load_order().read(), language)
    }

    /// The folders of the expansions that are on, in load order: one --mods each.
    pub fn mounted(&self) -> Vec<PathBuf> {
        self.load_order().read().iter().filter_map(|id| self.expansion(id).ok()).filter(|folder| folder.join(PACK_FILE).is_file()).collect()
    }

    fn load_order(&self) -> LoadOrder {
        LoadOrder::opt_in(&self.folder, is_pack_id)
    }
}

#[cfg(test)]
mod tests;
