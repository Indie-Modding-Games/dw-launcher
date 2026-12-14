use std::fs;
use std::path::{Path, PathBuf};

use super::{is_pack_id, PACK_FILE};
use crate::failure::{code, Failure, Result};
use crate::safe_zip::{self, ZipRules};
use crate::species::{is_species_id, yaml, LOAD_ORDER_FILE};

pub const MAX_UNPACKED_BYTES: u64 = 1024 * 1024 * 1024;
pub const MAX_FILES: usize = 20_000;
const MAX_DEPTH: usize = 10;
/// The pack-root folder of species folders, `species/<author>.<name>/`.
pub const SPECIES_FOLDER: &str = "species";
const MODS_LAYER: &str = "mods";

const RULES: ZipRules = ZipRules {
    max_zip_bytes: MAX_UNPACKED_BYTES,
    max_unpacked_bytes: MAX_UNPACKED_BYTES,
    max_files: MAX_FILES,
    max_depth: MAX_DEPTH,
    extensions: &["yaml", "json", "lua", "glb", "png", "ogg", "wav", "mid", "sf2", "rml", "rcss", "ttf", "otf", "txt", "md"],
    too_big: code::EXPANSION_TOO_BIG,
    unsafe_path: code::EXPANSION_UNSAFE,
    not_zip: (code::EXPANSION_INVALID, "package:not-zip"),
};

fn invalid(what: &str, reason: &str) -> Failure {
    Failure::new(code::EXPANSION_INVALID, format!("{what}:{reason}"))
}

/// Unpacks an expansion .zip into `staging` and checks it: the pack folder, named as its id, as the
/// zip's only folder (or its files at the zip's root). Returns that folder and the pack id.
pub fn stage(package: &Path, staging: &Path) -> Result<(PathBuf, String)> {
    let root = RULES.unpack(package, staging, PACK_FILE)?;
    let id = check_manifest(&root)?;
    if !safe_zip::named_as(&root, staging, &id) {
        return Err(invalid("folder", "not-the-id"));
    }
    check_names(&root, "")?;
    Ok((root, id))
}

fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0')))
}

fn check_manifest(root: &Path) -> Result<String> {
    let manifest = yaml::parse(&fs::read_to_string(root.join(PACK_FILE))?);
    let id = manifest.text_of("id").unwrap_or_default().to_string();
    if !is_pack_id(&id) {
        return Err(invalid("id", "bad-shape"));
    }
    if !manifest.text_of("version").is_some_and(is_version) {
        return Err(invalid("version", "bad-shape"));
    }
    if manifest.text_of("layer") != Some(MODS_LAYER) {
        return Err(invalid("layer", "not-mods"));
    }
    if let Some(license) = manifest.text_of("license") {
        if !is_asset_path(license) || !root.join(license).is_file() {
            return Err(invalid("license", "no-file"));
        }
    }
    Ok(id)
}

fn is_id_part(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// A file the game mounts must give an asset id: `<name>.<extension>` with one dot, in folders of
/// lowercase letters, digits and `_` (AssetId.cpp: assetIdOfFile).
fn is_asset_file(name: &str) -> bool {
    name.split_once('.').is_some_and(|(stem, extension)| is_id_part(stem) && !extension.is_empty() && extension.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

pub fn is_asset_path(path: &str) -> bool {
    path.rsplit_once('/').map_or(is_asset_file(path), |(folders, name)| folders.split('/').all(is_id_part) && is_asset_file(name))
}

fn check_names(folder: &Path, relative: &str) -> Result<()> {
    for entry in fs::read_dir(folder)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{relative}{name}");
        let at_root = relative.is_empty();
        if entry.file_type()?.is_dir() {
            if at_root && name == SPECIES_FOLDER {
                check_species(&entry.path())?;
            } else if is_id_part(&name) {
                check_names(&entry.path(), &format!("{path}/"))?;
            } else {
                return Err(invalid(&path, "bad-name"));
            }
        } else if !(at_root && name == PACK_FILE || is_asset_file(&name)) {
            return Err(invalid(&path, "bad-name"));
        }
    }
    Ok(())
}

/// The species folders are named as their ids, beside an optional load order; the game checks each
/// one when it loads them.
fn check_species(folder: &Path) -> Result<()> {
    for entry in fs::read_dir(folder)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let folder = entry.file_type()?.is_dir();
        if !folder && name == LOAD_ORDER_FILE {
            continue;
        }
        if !folder || !is_species_id(&name) {
            return Err(invalid(&format!("{SPECIES_FOLDER}/{name}"), "not-a-species"));
        }
    }
    Ok(())
}
