use super::*;
use std::fs;
use std::sync::atomic::AtomicBool;

use crate::android_content::content_storage::ContentStorage;
use crate::android_content::test_support::*;
use crate::layout::GAME_LOCK_FILE;

#[test]
fn new_packs_keep_the_set_they_replace_and_only_one() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs/game.pak"), b"apk game");
    write_file(&files.join("packs/.installed"), b"stamp");
    write_file(&files.join("content/base.pak"), b"disc");
    let storage = DirectStorage::new(files.clone(), Some("0.1.8".into()));
    assert!(!storage.has_previous_packs());
    send(&storage, dir.path(), &[("game.pak", "v1"), ("extra.pak", "e1")]);
    assert!(storage.has_previous_packs());
    assert_eq!(read(&files, "packs/game.pak"), "v1");
    assert_eq!(read(&files, "packs.previous/game.pak"), "apk game");
    assert_eq!(read(&files, "packs.previous/.installed"), "stamp", "the whole set, marker included");
    assert!(!files.join("packs.previous/extra.pak").exists());
    // A second update: the one before the previous goes, only current and previous stay.
    send(&storage, dir.path(), &[("game.pak", "v2")]);
    assert_eq!(read(&files, "packs/game.pak"), "v2");
    assert_eq!(read(&files, "packs.previous/game.pak"), "v1");
    assert_eq!(read(&files, "packs.previous/extra.pak"), "e1");
    // The player's content is not part of it, and no work folder is left.
    assert_eq!(read(&files, "content/base.pak"), "disc");
    assert!(!files.join("retired").exists() && !files.join("packs.previous.new").exists() && !files.join("packs.swap").exists());
    assert!(!files.join("content.previous").exists());
}

#[test]
fn a_failed_or_stopped_write_of_packs_keeps_the_old_previous_set() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs/game.pak"), b"v2");
    write_file(&files.join("packs.previous/game.pak"), b"v1");
    let storage = DirectStorage::new(files.clone(), None);
    let stopped = storage.write(Area::Packs, &staged_packs(dir.path(), &[("game.pak", "v3")]), &AtomicBool::new(true), &mut |_, _| {}).unwrap_err();
    assert_eq!(stopped.code, code::CANCELLED);
    assert_eq!(read(&files, "packs/game.pak"), "v2");
    assert_eq!(read(&files, "packs.previous/game.pak"), "v1");
    assert!(!files.join("packs.previous.new").exists());
}

#[test]
fn the_first_packs_without_any_before_leave_no_previous_set() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs.previous/old.pak"), b"stale");
    let storage = DirectStorage::new(files.clone(), None);
    send(&storage, dir.path(), &[("game.pak", "v1")]);
    assert!(!storage.has_previous_packs(), "a stale set is not left behind");
    assert_eq!(storage.rollback_packs().unwrap_err().code, code::NO_PREVIOUS);
}

#[test]
fn a_rollback_swaps_the_two_sets_and_can_be_undone() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs/game.pak"), b"apk game");
    write_file(&files.join("saves/slot1.sav"), b"save");
    write_file(&files.join("content/base.pak"), b"disc");
    let storage = DirectStorage::new(files.clone(), None);
    send(&storage, dir.path(), &[("game.pak", "v1"), ("extra.pak", "e1")]);
    storage.rollback_packs().unwrap();
    // The set before is exactly back (the pack the newer one added is gone) and the newer one is the previous.
    assert_eq!(read(&files, "packs/game.pak"), "apk game");
    assert!(!files.join("packs/extra.pak").exists());
    assert_eq!(read(&files, "packs.previous/game.pak"), "v1");
    assert_eq!(read(&files, "packs.previous/extra.pak"), "e1");
    assert!(!files.join("retired").exists() && !files.join("packs.swap").exists());
    assert_eq!(read(&files, "saves/slot1.sav"), "save");
    assert_eq!(read(&files, "content/base.pak"), "disc");
    // Going back again goes forward.
    storage.rollback_packs().unwrap();
    assert_eq!(read(&files, "packs/game.pak"), "v1");
    assert_eq!(read(&files, "packs/extra.pak"), "e1");
    assert_eq!(read(&files, "packs.previous/game.pak"), "apk game");
}

#[test]
fn a_rollback_whose_commit_failed_is_undone_in_process_and_reports_the_error() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    let moves = rollback_before_commit(&files);
    let storage = DirectStorage::new(files.clone(), None);
    let failure = storage.settle_rollback(Err(Failure::new(code::IO, "disk full")), moves, &files.join("retired/0")).unwrap_err();
    assert_eq!(failure.code, code::IO);
    // The newer packs are back, the previous set was not touched, nothing is left for the next start to decide.
    assert_eq!(read(&files, "packs/game.pak"), "v1");
    assert_eq!(read(&files, "packs.previous/game.pak"), "v0");
    assert!(!files.join("retired").exists());
}

#[test]
fn a_committed_rollback_keeps_the_set_it_left_as_the_previous_one() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    let moves = rollback_before_commit(&files);
    // A leftover of an earlier interrupted swap does not get in the way.
    write_file(&files.join("packs.previous.old/stale.pak"), b"stale");
    let storage = DirectStorage::new(files.clone(), None);
    storage.settle_rollback(Ok(()), moves, &files.join("retired/0")).unwrap();
    assert_eq!(read(&files, "packs/game.pak"), "v0");
    assert_eq!(read(&files, "packs.previous/game.pak"), "v1");
    assert!(!files.join("retired").exists() && !files.join("packs.previous.old").exists());
}

#[test]
fn a_previous_set_that_cannot_be_replaced_stays_instead_of_being_lost() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    let moves = rollback_before_commit(&files);
    // The set rolled back from is not where it should be: the old previous set is still there afterwards.
    fs::remove_dir_all(files.join("retired/0")).unwrap();
    let storage = DirectStorage::new(files.clone(), None);
    storage.settle_rollback(Ok(()), moves, &files.join("retired/0")).unwrap();
    assert_eq!(read(&files, "packs.previous/game.pak"), "v0");
    assert!(!files.join("packs.previous.old").exists());
}

#[test]
fn the_previous_set_of_another_game_build_is_dropped_and_a_usable_one_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs.previous/game.pak"), b"v0");
    let record = PacksApplied { game_version: "0.1.8".into(), packs_version: "0.1.8".into() };
    let new_build = DirectStorage::new(files.clone(), Some("0.1.9".into()));
    let same_build = DirectStorage::new(files.clone(), Some("0.1.8".into()));
    assert!(!same_build.drop_unusable_previous_packs(Some(&record)));
    assert!(files.join("packs.previous/game.pak").is_file());
    assert!(new_build.drop_unusable_previous_packs(Some(&record)));
    assert!(!files.join("packs.previous").exists());
    // Without a set nothing happens; a set without a record is not usable.
    assert!(!new_build.drop_unusable_previous_packs(Some(&record)));
    write_file(&files.join("packs.previous/game.pak"), b"v0");
    assert!(same_build.drop_unusable_previous_packs(None));
}

#[test]
fn an_unknown_game_build_keeps_the_previous_set() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs.previous/game.pak"), b"v0");
    let record = PacksApplied { game_version: "0.1.8".into(), packs_version: "0.1.8".into() };
    let unknown = DirectStorage::new(files.clone(), None);
    assert!(!unknown.drop_unusable_previous_packs(Some(&record)));
    assert!(!unknown.drop_unusable_previous_packs(None));
    assert!(files.join("packs.previous/game.pak").is_file());
}

#[test]
fn a_rollback_without_a_previous_set_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs/game.pak"), b"v1");
    let storage = DirectStorage::new(files.clone(), None);
    assert_eq!(storage.rollback_packs().unwrap_err().code, code::NO_PREVIOUS);
    assert_eq!(read(&files, "packs/game.pak"), "v1");
    assert!(!files.join("retired").exists() && !files.join("packs.swap").exists());
}

#[test]
fn a_rollback_interrupted_after_moving_the_packs_is_undone_at_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    // The process died after `packs` went to retired/0 and before the previous set came in.
    write_file(&files.join("retired/0/game.pak"), b"v1");
    write_file(&files.join("retired/.journal"), b"0\tpacks\n");
    write_file(&files.join("packs.previous/game.pak"), b"apk game");
    write_file(&files.join("packs.swap/game.pak"), b"apk game");
    DirectStorage::new(files.clone(), None).tidy();
    assert_eq!(read(&files, "packs/game.pak"), "v1");
    assert_eq!(read(&files, "packs.previous/game.pak"), "apk game");
    assert!(!files.join("retired").exists() && !files.join("packs.swap").exists());
}

#[test]
fn the_lock_of_a_dead_game_does_not_block_the_rollback_of_the_packs() {
    // The real check reads /proc for the game's process; the fake proc folder case that does block is
    // `nothing_is_written_while_the_game_runs`, which shares `game_running_in` with `rollback_packs`.
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("packs/game.pak"), b"v1");
    write_file(&files.join("packs.previous/game.pak"), b"v0");
    write_file(&files.join(GAME_LOCK_FILE), b"1");
    DirectStorage::new(files.clone(), None).rollback_packs().unwrap();
    assert_eq!(read(&files, "packs/game.pak"), "v0");
}
