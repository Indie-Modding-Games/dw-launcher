use std::fs;
use std::path::{Path, PathBuf};

use super::{is_species_id, yaml, FORMAT, LOAD_ORDER_FILE};
use crate::failure::Result;

const ENABLED_KEY: &str = "enabled";

/// load_order.yaml: the species the game loads, in order. The folders it leaves out are installed
/// but off; without the file the game loads every folder by name.
pub struct LoadOrder {
    folder: PathBuf,
}

impl LoadOrder {
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.to_path_buf() }
    }

    pub fn read(&self) -> Vec<String> {
        match fs::read_to_string(self.folder.join(LOAD_ORDER_FILE)) {
            Ok(text) => yaml::parse(&text).texts_of(ENABLED_KEY),
            Err(_) => installed_ids(&self.folder),
        }
    }

    fn write(&self, enabled: &[String]) -> Result<()> {
        fs::create_dir_all(&self.folder)?;
        let text = format!("format: {FORMAT}\n{}", yaml::write_list(ENABLED_KEY, enabled));
        let file = self.folder.join(LOAD_ORDER_FILE);
        let temporary = file.with_extension("yaml.tmp");
        fs::write(&temporary, text)?;
        fs::rename(temporary, file)?;
        Ok(())
    }

    /// Turns a species on (last in the order, unless it is on already) or off.
    pub fn enable(&self, id: &str, on: bool) -> Result<()> {
        let mut enabled = self.read();
        let listed = enabled.iter().any(|e| e == id);
        match (on, listed) {
            (true, false) => enabled.push(id.to_string()),
            (false, true) => enabled.retain(|e| e != id),
            _ => {}
        }
        self.write(&enabled)
    }

    pub fn forget(&self, id: &str) -> Result<()> {
        self.enable(id, false)
    }

    /// Moves an enabled species `step` places later (negative: earlier) in the order.
    pub fn move_by(&self, id: &str, step: isize) -> Result<()> {
        let mut enabled = self.read();
        let Some(at) = enabled.iter().position(|e| e == id) else { return Ok(()) };
        let to = at.saturating_add_signed(step).min(enabled.len() - 1);
        let moved = enabled.remove(at);
        enabled.insert(to, moved);
        self.write(&enabled)
    }
}

/// The installed species folders, by name.
pub fn installed_ids(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let mut ids: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_species_id(name))
        .collect();
    ids.sort();
    ids
}
