use super::*;
use crate::android_content::test_support::*;

#[test]
fn nothing_is_written_while_the_game_runs() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    let proc = dir.path().join("proc");
    write_file(&files.join("content/base.pak"), b"old");
    write_file(&files.join(GAME_LOCK_FILE), b"4242\n");
    // No such process: a lock left by a game that died does not count.
    assert!(!game_running_in(&files, &proc));
    // The pid belongs to another program: neither.
    write_file(&proc.join("4242/cmdline"), b"com.other.app\0");
    assert!(!game_running_in(&files, &proc));
    write_file(&proc.join("4242/cmdline"), b"org.indiemoddinggames.dwe:game\0");
    assert!(game_running_in(&files, &proc));
    // A pid that is not a number is no lock.
    write_file(&files.join(GAME_LOCK_FILE), b"nope");
    assert!(!game_running_in(&files, &proc));
}
