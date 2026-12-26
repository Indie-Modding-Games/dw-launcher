use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use semver::Version;
use serde::{Deserialize, Serialize};

use super::{extras_folder, Package};
use crate::failure::{Failure, Result};
use crate::store::write_atomically;

const RECORD_FILE: &str = "state.json";
const TRIES: u32 = 3;
const LAUNCHER: &str = env!("CARGO_PKG_VERSION");

/// `<data>/extras/state.json`: what is installed and what the player decided about it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    /// The newest manifest seen; an older one is refused.
    pub manifest: Option<Version>,
    pub packages: BTreeMap<String, Installed>,
    pub species: BTreeMap<String, Mark>,
    pub expansions: BTreeMap<String, Mark>,
    refused: BTreeMap<String, Refused>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Installed {
    pub version: String,
    pub sha256: String,
    pub min_game: String,
    /// The packs an expansion package brings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub packs: Vec<String>,
}

/// What a species or expansion folder of a package is. The hashes are of its files
/// (folders::hash_of).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Installed(String),
    /// Written before the folder is swapped, so a stop in between is no removal by the player.
    Installing { from: Option<String>, to: String },
    /// The player's own folder of that id.
    Theirs,
    /// The player removed it.
    Removed,
}

/// A package that came whole and did not pass its checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Refused {
    sha256: String,
    launcher: String,
    times: u32,
}

impl Record {
    pub fn read(data: &Path) -> Self {
        let text = fs::read_to_string(extras_folder(data).join(RECORD_FILE)).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn write(&self, data: &Path) -> Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(|e| Failure::io(e.to_string()))?;
        write_atomically(&extras_folder(data).join(RECORD_FILE), text.as_bytes())
    }

    pub fn has(&self, package: &Package) -> bool {
        self.packages.get(&package.id).is_some_and(|installed| installed.sha256 == package.sha256)
    }

    pub fn installed(&mut self, package: &Package) {
        let installed = Installed { version: package.version.clone(), sha256: package.sha256.clone(), min_game: package.min_game.clone(), packs: package.packs.clone() };
        self.packages.insert(package.id.clone(), installed);
        self.refused.remove(&package.id);
    }

    /// Whether to leave a package alone until it, or the launcher, changes.
    pub fn gave_up(&self, package: &Package) -> bool {
        self.refusal(package).is_some_and(|refused| refused.times >= TRIES)
    }

    pub fn refuse(&mut self, package: &Package) {
        let times = self.refusal(package).map_or(0, |refused| refused.times) + 1;
        self.refused.insert(package.id.clone(), Refused { sha256: package.sha256.clone(), launcher: LAUNCHER.into(), times });
    }

    fn refusal(&self, package: &Package) -> Option<&Refused> {
        self.refused.get(&package.id).filter(|refused| refused.sha256 == package.sha256 && refused.launcher == LAUNCHER)
    }
}
