//! The player's expansions (apps/docs/modding/expansions.md): content packs installed in
//! `<data>/expansions/<id>/`, mounted with --mods in the order of load_order.yaml.

mod catalog;
mod order;
mod zip_import;

use std::fs;
use std::path::{Path, PathBuf};

pub use catalog::Expansion;
pub use order::Parts;
pub use zip_import::{check_packs, RULES};

use crate::failure::{code, Failure, Result};
use crate::safe_zip;
use crate::species::{changes, installed_ids, LoadOrder};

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
    parts: Parts,
}

impl ExpansionStore {
    pub fn new(data: &Path) -> Self {
        Self { folder: expansions_folder(data), parts: Parts::new() }
    }

    /// The packs that came as part of another one: they are turned on, off and removed with it.
    pub fn with_parts(self, parts: Parts) -> Self {
        Self { parts, ..self }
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

    /// Installs a package, replacing the expansions of its ids; a new one stays off until the player
    /// turns it on, a replaced one keeps its place. Gives the ids.
    pub fn install(&self, package: &Path) -> Result<Vec<String>> {
        let _changes = changes();
        safe_zip::install_all_staged(&self.folder, |staging| zip_import::stage(package, staging))
    }

    /// Turns an expansion on with what it needs, or off with what needs it.
    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        let _changes = changes();
        self.expansion(id)?;
        if enabled {
            self.turn_on(id)
        } else {
            self.turn_off(id)
        }
    }

    /// For whoever holds `changes`.
    pub fn turn_on(&self, id: &str) -> Result<()> {
        let mut on = self.on();
        on.push(id.to_string());
        self.load_order().write(&order::arranged(&on, &self.needs()))
    }

    fn turn_off(&self, id: &str) -> Result<()> {
        let on = self.on();
        let off = order::leaving(id, &on, &self.needs(), &self.parts);
        self.load_order().write(&on.into_iter().filter(|id| !off.contains(id)).collect::<Vec<_>>())
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let _changes = changes();
        let folder = self.expansion(id)?;
        let needs = self.needs();
        self.turn_off(id)?;
        let needed = |part: &String| needs.iter().any(|(other, needs)| other != id && other != part && needs.contains(part));
        for part in self.parts.iter().filter(|(part, main)| *main == id && !needed(part)).map(|(part, _)| part) {
            if let Ok(folder) = self.expansion(part) {
                fs::remove_dir_all(folder)?;
            }
        }
        Ok(fs::remove_dir_all(folder)?)
    }

    pub fn move_by(&self, id: &str, step: isize) -> Result<()> {
        let _changes = changes();
        self.expansion(id)?;
        self.load_order().write(&order::moved(&self.on(), id, step, &self.needs(), &self.parts))
    }

    pub fn list(&self, language: &str) -> Vec<Expansion> {
        catalog::list(&self.folder, &self.on(), &self.parts, language)
    }

    /// The folders of the expansions that are on, in load order: one --mods each.
    pub fn mounted(&self) -> Vec<PathBuf> {
        self.on().iter().filter_map(|id| self.expansion(id).ok()).filter(|folder| folder.join(PACK_FILE).is_file()).collect()
    }

    /// The ones on, in load order: with what they need, whoever wrote the file.
    fn on(&self) -> Vec<String> {
        order::arranged(&self.load_order().read(), &self.needs())
    }

    fn needs(&self) -> order::Needs {
        catalog::needs(&self.folder, &installed_ids(&self.folder, is_pack_id))
    }

    fn load_order(&self) -> LoadOrder {
        LoadOrder::opt_in(&self.folder, is_pack_id)
    }
}

#[cfg(test)]
mod tests;
