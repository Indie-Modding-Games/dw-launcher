use std::path::Path;

use super::constants::{NEW_ID, NEW_PACK, UI_ADDONS_FILE};
use crate::layout::PACKS_FOLDER;
use crate::store::MAC_APP;

/// The declaration, not the pack alone: a pack whose engine is not linked into this build's game would not open.
pub fn declares_new_interface(declared: &str) -> bool {
    declared.lines().any(|line| line.trim() == NEW_ID)
}

/// Whether the game unpacked in `dir` can open the new interface: its package says so and its pack is there.
pub fn brings_new_interface(dir: &Path) -> bool {
    let declared = std::fs::read_to_string(dir.join(UI_ADDONS_FILE)).unwrap_or_default();
    declares_new_interface(&declared) && has_new_pack(dir)
}

fn has_new_pack(dir: &Path) -> bool {
    let in_mac_app = dir.join(MAC_APP).join("Contents").join("Resources").join(PACKS_FOLDER);
    [dir.join(PACKS_FOLDER), in_mac_app]
        .iter()
        .any(|packs| packs.join(format!("{NEW_PACK}.pak")).is_file() || packs.join(NEW_PACK).join("pack.yaml").is_file())
}
