use std::fs;
use std::path::Path;

use super::constants::{OTHER_FORM, OTHER_FORM_PREFIX};
use super::fs_ops::{exists, rename};
use super::moves::Moves;
use super::types::Area;
use crate::content::INSTALL_RECORD;
use crate::failure::Result;

pub(super) fn place(stage: &Path, target: &Path, area: Area, moves: &mut Moves) -> Result<()> {
    for name in entry_order(stage, area)? {
        let entry = target.join(&name);
        moves.vacate(&entry)?;
        rename(&stage.join(&name), &entry)?;
        if area == Area::Content {
            retire_other_form(&name, target, moves)?;
        }
    }
    Ok(())
}

fn entry_order(stage: &Path, area: Area) -> Result<Vec<String>> {
    let mut names: Vec<String> = fs::read_dir(stage)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    if area == Area::Content {
        names.sort_by_key(|name| name == INSTALL_RECORD);
    }
    Ok(names)
}

fn retire_other_form(placed: &str, target: &Path, moves: &mut Moves) -> Result<()> {
    let Some((_, other)) = OTHER_FORM.iter().find(|(form, _)| *form == placed) else {
        return Ok(());
    };
    let other = target.join(other);
    if !exists(&other) {
        return Ok(());
    }
    let name = moves.numbered(OTHER_FORM_PREFIX);
    moves.retire_as(&other, &name)
}

#[cfg(test)]
#[path = "tests/place.rs"]
mod tests;
