use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use super::{glb, is_species_id, sounds, yaml, FORMAT, SPECIES_FILE};
use crate::failure::{code, Failure, Result};
use crate::safe_zip::{self, ZipRules};

/// The game's limits for one species folder (SpeciesFolder.hpp).
pub const MAX_UNPACKED_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_FILES: usize = 256;
/// The longest side of a texture in model.glb (SpeciesFolderLimits::maxTextureSide).
pub const MAX_TEXTURE_SIDE: u32 = 2048;
const MAX_DEPTH: usize = 6;
const MODEL_FILE: &str = "model.glb";
const GLB_MAGIC: &[u8; 4] = b"glTF";
const REQUIRED_FILES: [&str; 2] = [SPECIES_FILE, "text/en.yaml"];
/// Required too, except in an egg, which has neither: every egg is the shared egg mesh.
const MODEL_FILES: [&str; 2] = [MODEL_FILE, "contract.yaml"];
/// An egg's own look: the shell painted over the shared egg mesh, a PNG of this size.
const EGG_SKIN_FILE: &str = "egg.png";
const EGG_SKIN_SIZE: (u32, u32) = (128, 64);
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const PNG_HEADER_BYTES: usize = 24;
/// An egg's file: its one `to:` edge is the baby it hatches into.
const HATCH_FILE: &str = "evolution.yaml";
const LEVELS: std::ops::RangeInclusive<u32> = 0..=6;
const EGG_LEVEL: u32 = 0;
const SHELLS: std::ops::RangeInclusive<u32> = 0..=3;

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
    let (id, egg) = check_definition(&root)?;
    if root != staging && root.file_name().and_then(|name| name.to_str()) != Some(id.as_str()) {
        return Err(invalid("folder", "not-the-id"));
    }
    check_files(&root, egg)?;
    if egg {
        check_hatch(&root)?;
    }
    sounds::check(&root, &yaml::parse(&fs::read_to_string(root.join(SPECIES_FILE))?))?;
    Ok((root, id))
}

/// The species id, and whether it is an egg (level 0 with no disc data).
fn check_definition(root: &Path) -> Result<(String, bool)> {
    let definition = yaml::parse(&fs::read_to_string(root.join(SPECIES_FILE))?);
    if definition.text_of("format") != Some(FORMAT) {
        return Err(invalid("format", "unsupported"));
    }
    let id = definition.text_of("id").unwrap_or_default().to_string();
    if !is_species_id(&id) {
        return Err(invalid("id", "bad-shape"));
    }
    let Some(level) = definition.text_of("level").and_then(|l| l.parse::<u32>().ok()).filter(|l| LEVELS.contains(l)) else {
        return Err(invalid("level", "out-of-range"));
    };
    let egg = level == EGG_LEVEL && definition.get("original").is_none();
    if let Some(shell) = definition.get("shell") {
        if !egg {
            return Err(invalid("shell", "not-an-egg"));
        }
        if !shell.text().and_then(|s| s.parse().ok()).is_some_and(|s| SHELLS.contains(&s)) {
            return Err(invalid("shell", "out-of-range"));
        }
    }
    if !definition.texts_of("requires").iter().all(|r| is_species_id(r)) {
        return Err(invalid("requires", "bad-shape"));
    }
    Ok((id, egg))
}

fn check_files(root: &Path, egg: bool) -> Result<()> {
    if let Some(missing) = REQUIRED_FILES.iter().find(|file| !root.join(file).is_file()) {
        return Err(invalid(missing, "missing"));
    }
    if egg {
        return check_egg_files(root);
    }
    if let Some(missing) = MODEL_FILES.iter().find(|file| !root.join(file).is_file()) {
        return Err(invalid(missing, "missing"));
    }
    let model = fs::read(root.join(MODEL_FILE)).unwrap_or_default();
    if !model.starts_with(GLB_MAGIC) {
        return Err(invalid(MODEL_FILE, "not-gltf"));
    }
    match glb::png_sizes(&model).into_iter().find(|&(width, height)| width.max(height) > MAX_TEXTURE_SIDE) {
        Some((width, height)) => Err(Failure::new(code::SPECIES_TEXTURE_TOO_BIG, format!("{width}x{height}"))),
        None => Ok(()),
    }
}

/// An egg has no model and may have a skin (SpeciesFolder.cpp: checkEgg).
fn check_egg_files(root: &Path) -> Result<()> {
    if let Some(model) = MODEL_FILES.iter().find(|file| root.join(file).is_file()) {
        return Err(invalid(model, "egg"));
    }
    let skin = root.join(EGG_SKIN_FILE);
    if !skin.is_file() {
        return Ok(());
    }
    let mut header = [0u8; PNG_HEADER_BYTES];
    let read = File::open(skin).and_then(|mut png| png.read_exact(&mut header));
    if read.is_err() || &header[..8] != PNG_SIGNATURE || &header[12..16] != b"IHDR" {
        return Err(invalid(EGG_SKIN_FILE, "not-png"));
    }
    let side = |at: usize| u32::from_be_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
    if (side(16), side(20)) != EGG_SKIN_SIZE {
        return Err(invalid(EGG_SKIN_FILE, "size"));
    }
    Ok(())
}

/// An egg names the baby it hatches into with one `to:` edge, which asks for nothing, and comes
/// from no species (SpeciesEgg.cpp: hatchOf).
fn check_hatch(root: &Path) -> Result<()> {
    let path = root.join(HATCH_FILE);
    if !path.is_file() {
        return Err(invalid(HATCH_FILE, "missing"));
    }
    let edges = yaml::parse(&fs::read_to_string(path)?);
    let hatch = edges.get("to").map_or(&[][..], yaml::Node::items);
    let one = hatch.len() == 1 && hatch[0].get("species").is_some() && hatch[0].get("requires").is_none();
    if !one || edges.get("from").is_some_and(|from| !from.items().is_empty()) {
        return Err(invalid(HATCH_FILE, "not-one-hatch"));
    }
    Ok(())
}
