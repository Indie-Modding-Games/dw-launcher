use super::types::PacksApplied;
use super::PACKS_PLATFORM;
use crate::manifest::{self, GameManifest};

/// The release's packs made for this phone's game. The game changes only with the APK and closes at the start with packs
/// of another version, so packs that do not name it are left alone; the plain `android-aarch64` ones are for older launchers.
pub fn packs_for_game(manifest: &GameManifest, game_version: Option<&str>) -> Option<String> {
    let key = format!("{PACKS_PLATFORM}-{}", game_version?);
    manifest.package(&key).is_some().then_some(key)
}

pub fn packs_update_needed(release_version: &str, game_version: Option<&str>, applied: Option<&PacksApplied>, previous: Option<&PacksApplied>) -> bool {
    if !manifest::is_newer(release_version, game_version) {
        return false;
    }
    let game = game_version.unwrap_or_default();
    if previous.is_some_and(|kept| kept.game_version == game && kept.packs_version == release_version) {
        return false;
    }
    match (applied, game_version) {
        (Some(done), Some(game)) if done.game_version == game => manifest::is_newer(release_version, Some(&done.packs_version)),
        _ => true,
    }
}

pub fn packs_of_build(game_version: Option<&str>) -> PacksApplied {
    let game = game_version.unwrap_or_default().to_string();
    PacksApplied { game_version: game.clone(), packs_version: game }
}

pub fn records_after_send(applied: Option<&PacksApplied>, game_version: Option<&str>, release: &str, kept: bool) -> (PacksApplied, Option<PacksApplied>) {
    let game = game_version.unwrap_or_default();
    let now = PacksApplied { game_version: game.to_string(), packs_version: release.to_string() };
    let before = applied.filter(|done| done.game_version == game).cloned().unwrap_or_else(|| packs_of_build(game_version));
    (now, kept.then_some(before))
}

pub fn swap_records(applied: &mut Option<PacksApplied>, previous: &mut Option<PacksApplied>) {
    std::mem::swap(applied, previous);
}

pub fn previous_packs_usable(kept: bool, record: Option<&PacksApplied>, game_version: Option<&str>) -> bool {
    kept && record.is_some_and(|r| r.game_version == game_version.unwrap_or_default())
}

#[cfg(test)]
#[path = "tests/packs_records.rs"]
mod tests;
