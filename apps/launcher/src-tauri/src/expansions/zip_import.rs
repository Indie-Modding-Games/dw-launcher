use std::collections::{BTreeSet, HashSet};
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

pub const RULES: ZipRules = ZipRules {
    max_zip_bytes: MAX_UNPACKED_BYTES,
    max_unpacked_bytes: MAX_UNPACKED_BYTES,
    max_files: MAX_FILES,
    max_depth: MAX_DEPTH,
    extensions: &["yaml", "json", "lua", "glb", "png", "webp", "ktx2", "ogg", "wav", "mid", "sf2", "rml", "rcss", "ttf", "otf", "txt", "md"],
    too_big: code::EXPANSION_TOO_BIG,
    unsafe_path: code::EXPANSION_UNSAFE,
    not_zip: (code::EXPANSION_INVALID, "package:not-zip"),
};

fn invalid(what: &str, reason: &str) -> Failure {
    Failure::new(code::EXPANSION_INVALID, format!("{what}:{reason}"))
}

/// Unpacks an expansion .zip into `staging` and checks it: the pack folder, named as its id, as the
/// zip's only folder (or its files at the zip's root), or several of them. Gives the folders and ids.
pub fn stage(package: &Path, staging: &Path) -> Result<Vec<(PathBuf, String)>> {
    let names = RULES.unpack_listed(package, staging)?;
    if let Some(root) = safe_zip::package_root(staging, PACK_FILE)? {
        let inside = root.strip_prefix(staging).ok().and_then(Path::to_str).unwrap_or_default().to_string();
        let id = check_pack(&root, &below(&names, &inside))?;
        if !safe_zip::named_as(&root, staging, &id) {
            return Err(invalid("folder", "not-the-id"));
        }
        return Ok(vec![(root, id)]);
    }
    let ids: BTreeSet<&str> = names.iter().filter_map(|name| name.split('/').next()).collect();
    if ids.iter().any(|id| !staging.join(id).join(PACK_FILE).is_file()) {
        return Err(Failure::new(code::EXPANSION_INVALID, format!("{PACK_FILE}:missing")));
    }
    check_packs(staging, &names, &ids.into_iter().map(str::to_string).collect::<Vec<_>>())
}

/// Checks the pack folders `ids`, and that `unpacked` holds nothing else.
pub fn check_packs(unpacked: &Path, names: &[String], ids: &[String]) -> Result<Vec<(PathBuf, String)>> {
    if let Some(name) = names.iter().find(|name| !ids.iter().any(|id| name.strip_prefix(id.as_str()).is_some_and(|rest| rest.starts_with('/')))) {
        return Err(invalid(name, "bad-name"));
    }
    ids.iter().map(|id| {
        let root = unpacked.join(id);
        if !root.join(PACK_FILE).is_file() {
            return Err(Failure::new(code::EXPANSION_INVALID, format!("{PACK_FILE}:missing")));
        }
        if check_pack(&root, &below(names, id))? != *id {
            return Err(invalid("folder", "not-the-id"));
        }
        Ok((root, id.clone()))
    }).collect()
}

/// The `names` inside `folder`, from there; all of them for no folder.
fn below(names: &[String], folder: &str) -> Vec<String> {
    let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
    names.iter().filter_map(|name| name.strip_prefix(&prefix)).filter(|name| !name.is_empty()).map(str::to_string).collect()
}

fn check_pack(root: &Path, names: &[String]) -> Result<String> {
    let id = check_manifest(root)?;
    check_names(names)?;
    Ok(id)
}

/// `X.Y.Z` as numbers; the lowest for any other text.
pub fn parse_version(text: &str) -> [u64; 3] {
    let mut parts = text.split('.').map(|part| part.parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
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

/// The names the zip holds, not what reached the disk: a disk that ignores case (Windows, macOS)
/// writes `LICENSE.txt` over `license.txt`, so the folder alone would hide both the bad name and the
/// lost file. Two entries that only differ in case are refused for that reason too.
fn check_names(names: &[String]) -> Result<()> {
    let mut seen = HashSet::new();
    for name in names {
        let (path, folder) = name.strip_suffix('/').map_or((name.as_str(), false), |path| (path, true));
        check_name(path, folder)?;
        if !seen.insert(path.to_ascii_lowercase()) {
            return Err(RULES.unsafe_path(name));
        }
    }
    Ok(())
}

fn check_name(path: &str, folder: bool) -> Result<()> {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() > 1 && parts[0] == SPECIES_FOLDER {
        return check_species(parts[1], parts.len() == 2 && !folder);
    }
    let folders = if folder { parts.len() } else { parts.len() - 1 };
    for (i, part) in parts[..folders].iter().enumerate() {
        if !(i == 0 && *part == SPECIES_FOLDER) && !is_id_part(part) {
            return Err(invalid(&parts[..=i].join("/"), "bad-name"));
        }
    }
    let file = parts[folders..].first();
    match file {
        Some(name) if !(parts.len() == 1 && *name == PACK_FILE || is_asset_file(name)) => Err(invalid(path, "bad-name")),
        _ => Ok(()),
    }
}

/// The species folders are named as their ids, beside an optional load order; the game checks each
/// one when it loads them.
fn check_species(name: &str, file: bool) -> Result<()> {
    if file && name == LOAD_ORDER_FILE {
        return Ok(());
    }
    if file || !is_species_id(name) {
        return Err(invalid(&format!("{SPECIES_FOLDER}/{name}"), "not-a-species"));
    }
    Ok(())
}
