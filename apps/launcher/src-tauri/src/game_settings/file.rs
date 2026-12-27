use std::io::ErrorKind;
use std::path::Path;

use super::merge_settings;
use crate::failure::Result;
use crate::layout::GAME_SETTINGS_BACKUP_EXTENSION;
use crate::store::write_atomically;

/// The game's settings; empty when it has none yet. A file that does not read is an error, so it is never replaced.
pub fn read_file(file: &Path) -> Result<String> {
    match std::fs::read_to_string(file) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        read => Ok(read?),
    }
}

/// Keeps every other line; the first time the file is copied beside it so what the player had can be put back.
pub fn write_file(file: &Path, values: &[(&str, String)]) -> Result<()> {
    let existing = read_file(file)?;
    let backup = file.with_extension(GAME_SETTINGS_BACKUP_EXTENSION);
    if !existing.is_empty() && !backup.exists() {
        let _ = std::fs::write(&backup, &existing);
    }
    write_atomically(file, merge_settings(&existing, values).as_bytes())
}
