use super::*;

#[test]
fn only_packs_made_for_this_game_are_taken() {
    let manifest = |key: &str| -> GameManifest {
        let package = serde_json::json!({ "asset": "packs.tar.xz", "size": 1, "sha256": "0".repeat(64), "signature": "" });
        serde_json::from_value(serde_json::json!({ "schema": 1, "version": "0.9.0-preview.1300", "extractor_version": 18, "packages": { key: package } })).unwrap()
    };
    let own = "android-aarch64-0.9.0-preview.1240";
    assert_eq!(packs_for_game(&manifest(own), Some("0.9.0-preview.1240")).as_deref(), Some(own));
    assert_eq!(packs_for_game(&manifest(own), Some("0.9.0-preview.1226")), None);
    assert_eq!(packs_for_game(&manifest("android-aarch64"), Some("0.9.0-preview.1240")), None);
    assert_eq!(packs_for_game(&manifest(own), None), None);
}

#[test]
fn the_team_packs_go_only_when_newer_and_not_sent_twice() {
    let applied = |game: &str, packs: &str| Some(PacksApplied { game_version: game.into(), packs_version: packs.into() });
    // Older or equal to what the game build carries: nothing to send.
    assert!(!packs_update_needed("0.1.0-beta.10", Some("0.1.0-beta.10"), None, None));
    assert!(!packs_update_needed("0.1.0-beta.9", Some("0.1.0-beta.10"), None, None));
    // Newer: send, unless the launcher already sent that (or a newer one) for this build.
    assert!(packs_update_needed("0.1.0-beta.11", Some("0.1.0-beta.10"), None, None));
    assert!(!packs_update_needed("0.1.0-beta.11", Some("0.1.0-beta.10"), applied("0.1.0-beta.10", "0.1.0-beta.11").as_ref(), None));
    assert!(packs_update_needed("0.1.0-beta.12", Some("0.1.0-beta.10"), applied("0.1.0-beta.10", "0.1.0-beta.11").as_ref(), None));
    // A new game build overwrote the packs: the old record does not count.
    assert!(packs_update_needed("0.1.0-beta.12", Some("0.1.0-beta.11"), applied("0.1.0-beta.10", "0.1.0-beta.12").as_ref(), None));
    // No game version known: whatever is published is new.
    assert!(packs_update_needed("0.1.0-beta.1", None, None, None));
    // The player went back from beta.11 (it is the kept set now): it is not offered again, a newer one is.
    let back = applied("0.1.0-beta.10", "0.1.0-beta.10");
    let kept = applied("0.1.0-beta.10", "0.1.0-beta.11");
    assert!(!packs_update_needed("0.1.0-beta.11", Some("0.1.0-beta.10"), back.as_ref(), kept.as_ref()));
    assert!(packs_update_needed("0.1.0-beta.12", Some("0.1.0-beta.10"), back.as_ref(), kept.as_ref()));
    // A kept set of another game build says nothing about this one.
    let other = applied("0.1.0-beta.9", "0.1.0-beta.11");
    assert!(packs_update_needed("0.1.0-beta.11", Some("0.1.0-beta.10"), back.as_ref(), other.as_ref()));
}

#[test]
fn the_records_follow_the_sets() {
    let packs = |game: &str, packs: &str| PacksApplied { game_version: game.into(), packs_version: packs.into() };
    // Never sent before: the previous set is the build's own packs.
    let (now, kept) = records_after_send(None, Some("0.1.8"), "0.1.9", true);
    assert_eq!(now, packs("0.1.8", "0.1.9"));
    assert_eq!(kept, Some(packs("0.1.8", "0.1.8")));
    // Sent before for this build: that is the previous one; for another build it does not count.
    assert_eq!(records_after_send(Some(&now), Some("0.1.8"), "0.1.10", true).1, Some(packs("0.1.8", "0.1.9")));
    assert_eq!(records_after_send(Some(&now), Some("0.1.9"), "0.1.10", true).1, Some(packs("0.1.9", "0.1.9")));
    assert_eq!(records_after_send(Some(&now), Some("0.1.8"), "0.1.10", false).1, None);
    // A rollback swaps; a set of another build is not one to go back to.
    let (mut applied, mut previous) = (Some(packs("0.1.8", "0.1.10")), Some(packs("0.1.8", "0.1.9")));
    swap_records(&mut applied, &mut previous);
    assert_eq!((applied.clone(), previous.clone()), (Some(packs("0.1.8", "0.1.9")), Some(packs("0.1.8", "0.1.10"))));
    assert!(previous_packs_usable(true, previous.as_ref(), Some("0.1.8")));
    assert!(!previous_packs_usable(true, previous.as_ref(), Some("0.1.9")));
    assert!(!previous_packs_usable(false, previous.as_ref(), Some("0.1.8")));
    assert!(!previous_packs_usable(true, None, Some("0.1.8")));
}
