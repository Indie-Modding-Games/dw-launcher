pub mod picked;
pub mod png;

use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::failure::{code, Failure, Result};
use picked::Picked;
use png::Size;

mod summary;
pub use summary::*;
mod catalogue;
pub use catalogue::*;
mod import;
mod overview;

pub const FOLDER: &str = "custom-images";
const PACK_FOLDER: &str = "pack";
const ORIGINALS_FOLDER: &str = "originals";
const INCOMING_FOLDER: &str = "incoming";
const STATE_FILE: &str = "state.json";
const STAMP_FILE: &str = "originals.stamp";
const MANIFEST_FILE: &str = "pack.yaml";
const MANIFEST: &str = include_str!("pack.yaml");
/// What dwx export-images writes beside the images (an export copies it) and the name of the guide.
const MAPS_FILE: &str = "maps.tsv";
const README_FILE: &str = "README.txt";
/// The guide written with an export, by the launcher's language (English for any other).
fn readme(language: &str) -> &'static str {
    if language == "es" { include_str!("readme_es.txt") } else { include_str!("readme_en.txt") }
}
const EXPORT_FOLDER: &str = "dwe-images";
const PNG_EXTENSION: &str = ".png";
/// The two kinds of image and how their names are made: map/<map>/background_<variant>.png and
/// texture/<folders>/<image>_palette<N>.png.
const MAP_ROOT: &str = "map";
const TEXTURE_ROOT: &str = "texture";
const BACKGROUND_PREFIX: &str = "background_";
const PALETTE_SUFFIX: &str = "_palette";
/// The order of a map's backgrounds; any other variant follows by name.
const VARIANT_ORDER: [&str; 3] = ["day", "dusk", "night"];
const PNG_DATA_URL: &str = "data:image/png;base64,";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    enabled: bool,
}

pub struct CustomImages {
    root: PathBuf,
}

impl CustomImages {
    pub fn new(data: &Path) -> Self {
        Self { root: data.join(FOLDER) }
    }

    pub fn pack(&self) -> PathBuf {
        self.root.join(PACK_FOLDER)
    }

    pub fn originals(&self) -> PathBuf {
        self.root.join(ORIGINALS_FOLDER)
    }

    fn state(&self) -> State {
        fs::read(self.root.join(STATE_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(State { enabled: true })
    }

    pub fn enabled(&self) -> bool {
        self.state().enabled
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<()> {
        let text = serde_json::to_vec(&State { enabled }).map_err(|e| Failure::new(code::IO, e.to_string()))?;
        crate::store::write_atomically(&self.root.join(STATE_FILE), &text)
    }

    /// The images in the pack, by their path in it.
    fn custom_targets(&self) -> BTreeSet<String> {
        if !self.pack().is_dir() {
            return BTreeSet::new();
        }
        Picked::Folder(self.pack())
            .names().unwrap_or_default().into_iter().filter(|name| name.ends_with(PNG_EXTENSION)).collect()
    }

    /// The pack the game mounts: on, and with at least one image.
    pub fn active_pack(&self) -> Option<PathBuf> {
        (self.enabled() && !self.custom_targets().is_empty()).then(|| self.pack())
    }

    /// Whether the export matches what is installed now (stamp: the game and the content).
    pub fn prepared(&self, stamp: &str) -> bool {
        fs::read_to_string(self.root.join(STAMP_FILE)).is_ok_and(|saved| saved == stamp)
            && self.originals().join(MAPS_FILE).is_file()
    }

    pub fn mark_prepared(&self, stamp: &str) -> Result<()> {
        crate::store::write_atomically(&self.root.join(STAMP_FILE), stamp.as_bytes())
    }

    pub fn catalogue(&self) -> Result<Catalogue> {
        Catalogue::load(&self.originals())
    }

    /// Removes every image the player loaded.
    pub fn remove_all(&self) -> Result<()> {
        if self.pack().exists() {
            fs::remove_dir_all(self.pack())?;
        }
        Ok(())
    }

    /// Writes an image into the pack: through a folder outside it, so the pack never holds a half
    /// written file (whose name would be no asset).
    fn store(&self, target: &str, bytes: &[u8]) -> Result<()> {
        let pack = self.pack();
        if !pack.join(MANIFEST_FILE).is_file() {
            crate::store::write_atomically(&pack.join(MANIFEST_FILE), MANIFEST.as_bytes())?;
        }
        let incoming = self.root.join(INCOMING_FOLDER);
        fs::create_dir_all(&incoming)?;
        let temporary = incoming.join(target.replace('/', "__"));
        fs::write(&temporary, bytes)?;
        let destination = pack.join(target);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(&temporary, &destination)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
