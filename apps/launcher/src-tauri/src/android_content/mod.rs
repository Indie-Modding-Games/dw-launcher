#![cfg_attr(not(target_os = "android"), allow(dead_code))]

mod constants;
mod content_storage;
mod direct_storage;
mod fs_ops;
mod game_lock;
#[cfg(target_os = "android")]
mod install;
mod journal;
mod moves;
mod packs_records;
mod packs_rollback;
mod picked;
mod place;
#[cfg(test)]
mod test_support;
mod types;

pub use constants::PACKS_PLATFORM;
pub use content_storage::ContentStorage;
pub use direct_storage::DirectStorage;
pub use game_lock::game_running;
#[cfg(target_os = "android")]
pub use game_lock::watch_game;
#[cfg(target_os = "android")]
pub use install::{files_folder, install_picked, send_packs, storage};
pub use packs_records::{packs_for_game, packs_of_build, packs_update_needed, previous_packs_usable, records_after_send, swap_records};
pub use picked::{copy_picked, copy_share, picked_extension, share};
pub use types::{Area, InstalledContent, PacksApplied};
