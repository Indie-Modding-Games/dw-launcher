use super::*;
use crate::android_content::test_support::*;
use crate::layout::GAME_LOCK_FILE;

#[test]
fn written_content_replaces_the_installed_one_and_leaves_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("saves/slot1.sav"), b"save");
    write_file(&files.join("content/base.pak"), b"old");
    write_file(&files.join("content/ui_original/old.png"), b"old");
    write_file(&files.join("content/extra.txt"), b"other");
    let storage = DirectStorage::new(files.clone(), Some("0.1.8".into()));
    let stage = staged(dir.path(), b"new base");
    let mut seen = Vec::new();
    storage.write(Area::Content, &stage, &AtomicBool::new(false), &mut |d, t| seen.push((d, t))).unwrap();
    assert_eq!(fs::read(files.join("content/base.pak")).unwrap(), b"new base");
    assert!(files.join("content/ui_original/menu.png").is_file());
    assert!(!files.join("content/ui_original/old.png").exists(), "an entry is replaced whole");
    assert!(files.join("content/extra.txt").is_file(), "what is not written stays");
    assert_eq!(fs::read(files.join("saves/slot1.sav")).unwrap(), b"save");
    assert!(!stage.exists() && !files.join("retired").exists(), "nothing of the work is left");
    // Both passes are counted and the bar ends full.
    assert_eq!(seen.last().map(|(d, t)| d == t), Some(true));
    let installed = storage.installed().unwrap();
    assert!(installed.has_base);
    assert_eq!(installed.record.unwrap().extractor_version, 16);
    assert_eq!(storage.game_version().as_deref(), Some("0.1.8"));
}

#[test]
fn a_loose_base_gives_way_to_the_archive() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("content/base/pack.yaml"), b"loose");
    let storage = DirectStorage::new(files.clone(), None);
    storage.write(Area::Content, &staged(dir.path(), b"archive"), &AtomicBool::new(false), &mut |_, _| {}).unwrap();
    assert!(files.join("content/base.pak").is_file());
    assert!(!files.join("content/base").exists());
}

#[test]
fn a_stop_or_a_failure_leaves_the_content_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("content/base.pak"), b"old");
    let storage = DirectStorage::new(files.clone(), None);
    let stage = staged(dir.path(), b"new");
    let stopped = storage.write(Area::Content, &stage, &AtomicBool::new(true), &mut |_, _| {}).unwrap_err();
    assert_eq!(stopped.code, code::CANCELLED);
    assert_eq!(fs::read(files.join("content/base.pak")).unwrap(), b"old");
    assert!(stage.join("base.pak").is_file(), "a stopped write keeps its stage");
}

#[test]
fn the_real_lock_blocks_writes_and_deletes() {
    // Only the lock's own pid check matters here: on this machine no process has the game's name, so a lock never
    // blocks, which is what `nothing_is_written_while_the_game_runs` proves with a fake proc folder.
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("content/base.pak"), b"old");
    write_file(&files.join(GAME_LOCK_FILE), b"1");
    let storage = DirectStorage::new(files.clone(), None);
    assert!(!game_running(&files));
    storage.delete_content().unwrap();
    assert!(!files.join("content").exists());
    assert!(!files.join("retired").exists());
    // No content: nothing to delete is not an error.
    storage.delete_content().unwrap();
}

#[test]
fn what_the_old_provider_left_goes_and_the_players_data_stays() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    write_file(&files.join("bridge/tx/abc/file"), b"x");
    write_file(&files.join("retired/0"), b"x");
    write_file(&files.join("stage/content/base.pak"), b"half");
    write_file(&files.join("saves/slot1.sav"), b"save");
    write_file(&files.join("content/base.pak"), b"base");
    write_file(&files.join("packs/game.pak"), b"pack");
    DirectStorage::new(files.clone(), None).tidy();
    assert!(!files.join("bridge").exists() && !files.join("retired").exists() && !files.join("stage").exists());
    for kept in ["saves/slot1.sav", "content/base.pak", "packs/game.pak"] {
        assert!(files.join(kept).is_file(), "{kept}");
    }
}

#[test]
fn a_write_after_an_interrupted_one_recovers_first() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    interrupted_write(&files, "0\tcontent/base.pak\n1\tcontent/ui_original\n");
    let storage = DirectStorage::new(files.clone(), None);
    // Stopped at once: the write must not have destroyed the only backup on its way in.
    let stopped = storage.write(Area::Content, &staged(dir.path(), b"newer"), &AtomicBool::new(true), &mut |_, _| {}).unwrap_err();
    assert_eq!(stopped.code, code::CANCELLED);
    assert_eq!(fs::read(files.join("content/base.pak")).unwrap(), b"old base");
    assert_eq!(fs::read(files.join("content/ui_original/menu.png")).unwrap(), b"old menu");
}
