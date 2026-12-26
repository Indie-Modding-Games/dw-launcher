//! The player's species packages (apps/docs/modding/species.md): installed in
//! `<data>/species/<author.name>/`, loaded by the game in the order of load_order.yaml.

mod catalog;
mod glb;
mod load_order;
mod report;
mod sounds;
pub mod yaml;
mod zip_import;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

pub use catalog::Species;
pub use load_order::{installed_ids, LoadOrder};
pub use report::{LoadNote, LoadReport};
pub use zip_import::check_folder;

use crate::failure::{code, Failure, Result};
use crate::safe_zip;

pub const SPECIES_FOLDER: &str = "species";
pub const SPECIES_FILE: &str = "species.yaml";
pub const LOAD_ORDER_FILE: &str = "load_order.yaml";
pub const LOAD_REPORT_FILE: &str = "load_report.yaml";
pub const FORMAT: &str = "1";
const ID_SEPARATOR: char = '.';
const MAX_ID_PART: usize = 64;

pub fn species_folder(data: &Path) -> PathBuf {
    data.join(SPECIES_FOLDER)
}

/// `author.name`: each part lowercase letters, digits and `_` (the game's SpeciesId).
pub fn is_species_id(id: &str) -> bool {
    let part = |p: &str| !p.is_empty() && p.len() <= MAX_ID_PART && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    id.split_once(ID_SEPARATOR).is_some_and(|(author, name)| part(author) && part(name))
}

static CHANGES: Mutex<()> = Mutex::new(());

/// Held while the species folder changes: the player's changes and the team's content (extras/).
pub fn changes() -> MutexGuard<'static, ()> {
    CHANGES.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub struct SpeciesStore {
    folder: PathBuf,
}

impl SpeciesStore {
    pub fn new(data: &Path) -> Self {
        Self { folder: species_folder(data) }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    fn species(&self, id: &str) -> Result<PathBuf> {
        let folder = self.folder.join(id);
        if is_species_id(id) && fs::symlink_metadata(&folder).is_ok_and(|m| m.is_dir()) {
            Ok(folder)
        } else {
            Err(Failure::new(code::SPECIES_NOT_FOUND, id.to_string()))
        }
    }

    pub fn install(&self, package: &Path) -> Result<String> {
        let _changes = changes();
        let id = safe_zip::install_staged(&self.folder, |staging| zip_import::stage(package, staging))?;
        self.load_order().enable(&id, true)?;
        Ok(id)
    }

    /// For whoever holds `changes`.
    pub fn turn_on(&self, id: &str) -> Result<()> {
        self.load_order().enable(id, true)
    }

    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        let _changes = changes();
        self.species(id)?;
        if !enabled {
            self.refuse_essential(id)?;
        }
        self.load_order().enable(id, enabled)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let _changes = changes();
        let folder = self.species(id)?;
        self.refuse_essential(id)?;
        fs::remove_dir_all(folder)?;
        self.load_order().forget(id)
    }

    pub fn move_by(&self, id: &str, step: isize) -> Result<()> {
        let _changes = changes();
        self.species(id)?;
        self.load_order().move_by(id, step)
    }

    pub fn list(&self, language: &str) -> Vec<Species> {
        let mut all = catalog::list(&self.folder, &self.load_order().read(), language);
        let essentials = self.essential_ids();
        for species in &mut all {
            species.essential = essentials.contains(&species.id);
        }
        all
    }

    /// The folder ids of the species the last load report lists as essential.
    fn essential_ids(&self) -> Vec<String> {
        let essentials = self.load_report().map(|r| r.essentials).unwrap_or_default();
        essentials.iter().map(|id| report::species_folder_id(id)).collect()
    }

    /// The game's last load report: `<data>/load_report.yaml` (--load-report), or the species
    /// folder's from a game before it.
    pub fn load_report(&self) -> Option<LoadReport> {
        let data = self.folder.parent().map(|data| data.join(LOAD_REPORT_FILE));
        data.and_then(|file| report::read(&file)).or_else(|| report::read(&self.folder.join(LOAD_REPORT_FILE)))
    }

    /// The base game needs a species its last load report lists as essential: it stays.
    fn refuse_essential(&self, id: &str) -> Result<()> {
        if self.essential_ids().iter().any(|essential| essential == id) {
            return Err(Failure::new(code::SPECIES_ESSENTIAL, id.to_string()));
        }
        Ok(())
    }

    fn load_order(&self) -> LoadOrder {
        LoadOrder::new(&self.folder)
    }
}

#[cfg(test)]
pub(crate) mod tests;
