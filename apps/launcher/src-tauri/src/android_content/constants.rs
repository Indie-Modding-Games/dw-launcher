use std::time::Duration;

use crate::content::{BASE_ARCHIVE, BASE_PACK, CARD_ARCHIVE, CARD_PACK};
use crate::layout::{OLD_BRIDGE_FOLDER, PACKS_SWAP_FOLDER, PREVIOUS_PACKS_NEW_FOLDER, PREVIOUS_PACKS_OLD_FOLDER, STAGE_FOLDER};

pub const PACKS_PLATFORM: &str = "android-aarch64";

pub(super) const COPY_SHARE: u64 = 30;
pub(super) const WORK_SHARE: u64 = 85;

pub(super) const JOURNAL_COMMITTED: &str = "committed";
pub(super) const JOURNAL_NONE: &str = "-";

pub(super) const OTHER_FORM: [(&str, &str); 4] =
    [(BASE_ARCHIVE, BASE_PACK), (BASE_PACK, BASE_ARCHIVE), (CARD_ARCHIVE, CARD_PACK), (CARD_PACK, CARD_ARCHIVE)];
pub(super) const OTHER_FORM_PREFIX: &str = "other";

pub(super) const ORPHAN_FOLDERS: [&str; 5] =
    [OLD_BRIDGE_FOLDER, PREVIOUS_PACKS_NEW_FOLDER, PREVIOUS_PACKS_OLD_FOLDER, PACKS_SWAP_FOLDER, STAGE_FOLDER];

pub(super) const PROC_FOLDER: &str = "/proc";
pub(super) const CMDLINE_FILE: &str = "cmdline";
pub(super) const GAME_POLL: Duration = Duration::from_millis(700);

pub(super) const PICKED_FALLBACK_NAME: &str = "disc.bin";
pub(super) const CUE_EXTENSION: &str = "cue";
pub(super) const UNPACKED_FOLDER: &str = "unpacked";
pub(super) const UNKNOWN_EXTENSION: &str = "?";
