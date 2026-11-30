use super::*;
use crate::android_content::journal::{roll_back, Journal};
use crate::android_content::test_support::*;

#[test]
fn a_move_that_fails_half_way_puts_everything_back() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("files/packs");
    write_file(&target.join("b.pak"), b"old b");
    let stage = dir.path().join("stage/packs");
    write_file(&stage.join("a.pak"), b"new a");
    write_file(&stage.join("b.pak"), b"new b");
    // a.pak lands; b.pak must retire the old one first and its retired folder is not there: the move fails.
    let journal = Journal::create(&dir.path().join("journal"), dir.path(), &dir.path().join("no-such-folder")).unwrap();
    let mut moves = Moves::with(journal, dir.path().join("no-such-folder"));
    let outcome = place(&stage, &target, Area::Packs, &mut moves);
    assert!(outcome.is_err());
    assert!(target.join("a.pak").is_file());
    assert!(roll_back(moves.moved()));
    assert!(!target.join("a.pak").exists(), "what landed goes");
    assert_eq!(fs::read(target.join("b.pak")).unwrap(), b"old b");
}
