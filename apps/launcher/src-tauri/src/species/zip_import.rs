use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use super::{is_species_id, yaml, FORMAT, SPECIES_FILE};
use crate::failure::{code, Failure, Result};
use crate::safe_zip::{self, ZipRules};

/// The game's limits for one species folder (SpeciesFolder.hpp).
pub const MAX_UNPACKED_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_FILES: usize = 256;
const MAX_DEPTH: usize = 6;
const MODEL_FILE: &str = "model.glb";
const GLB_MAGIC: &[u8; 4] = b"glTF";
const REQUIRED_FILES: [&str; 4] = [SPECIES_FILE, MODEL_FILE, "contract.yaml", "text/en.yaml"];
const LEVELS: std::ops::RangeInclusive<u32> = 1..=5;

const RULES: ZipRules = ZipRules {
    max_zip_bytes: MAX_UNPACKED_BYTES,
    max_unpacked_bytes: MAX_UNPACKED_BYTES,
    max_files: MAX_FILES,
    max_depth: MAX_DEPTH,
    extensions: &["yaml", "glb", "png", "ogg"],
    too_big: code::SPECIES_TOO_BIG,
    unsafe_path: code::SPECIES_UNSAFE,
    not_zip: (code::SPECIES_INVALID, "package:not-zip"),
};

fn invalid(what: &str, reason: &str) -> Failure {
    Failure::new(code::SPECIES_INVALID, format!("{what}:{reason}"))
}

/// Unpacks a species .zip into `staging` and checks it: the species folder at the zip's root or
/// as its only folder, named as its id. Returns that folder and the species id.
pub fn stage(package: &Path, staging: &Path) -> Result<(PathBuf, String)> {
    if !package.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
        return Err(invalid("package", "not-zip"));
    }
    if !package.is_file() {
        return Err(Failure::new(code::MISSING_FILE, package.display().to_string()));
    }
    fs::create_dir_all(staging)?;
    RULES.unzip(package, staging)?;
    let root = safe_zip::package_root(staging, SPECIES_FILE)?.ok_or_else(|| invalid(SPECIES_FILE, "missing"))?;
    let id = check_definition(&root)?;
    if root != staging && root.file_name().and_then(|name| name.to_str()) != Some(id.as_str()) {
        return Err(invalid("folder", "not-the-id"));
    }
    check_files(&root)?;
    Ok((root, id))
}

fn check_definition(root: &Path) -> Result<String> {
    let definition = yaml::parse(&fs::read_to_string(root.join(SPECIES_FILE))?);
    if definition.text_of("format") != Some(FORMAT) {
        return Err(invalid("format", "unsupported"));
    }
    let id = definition.text_of("id").unwrap_or_default().to_string();
    if !is_species_id(&id) {
        return Err(invalid("id", "bad-shape"));
    }
    if !definition.text_of("level").and_then(|l| l.parse().ok()).is_some_and(|l| LEVELS.contains(&l)) {
        return Err(invalid("level", "out-of-range"));
    }
    if !definition.texts_of("requires").iter().all(|r| is_species_id(r)) {
        return Err(invalid("requires", "bad-shape"));
    }
    Ok(id)
}

fn check_files(root: &Path) -> Result<()> {
    if let Some(missing) = REQUIRED_FILES.iter().find(|file| !root.join(file).is_file()) {
        return Err(invalid(missing, "missing"));
    }
    let mut magic = [0u8; 4];
    let read = File::open(root.join(MODEL_FILE)).and_then(|mut model| model.read_exact(&mut magic));
    if read.is_err() || &magic != GLB_MAGIC {
        return Err(invalid(MODEL_FILE, "not-gltf"));
    }
    Ok(())
}
