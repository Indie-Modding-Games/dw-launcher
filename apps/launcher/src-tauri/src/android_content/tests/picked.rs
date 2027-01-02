use super::*;
use std::io::Cursor;

#[test]
fn only_what_a_phone_can_read_is_accepted() {
    assert_eq!(picked_extension("Game (USA).BIN").unwrap(), "bin");
    assert_eq!(picked_extension("disc.iso").unwrap(), "iso");
    assert_eq!(picked_extension("disc.zip").unwrap(), "zip");
    assert_eq!(picked_extension("disc.7z").unwrap(), "7z");
    // A cue sheet comes with the bin files it names (picked together).
    assert_eq!(picked_extension("disc.cue").unwrap(), "cue");
    assert_eq!(picked_extension("disc.chd").unwrap_err(), Failure::new(code::UNSUPPORTED_FORMAT, "chd"));
    assert_eq!(picked_extension("disc").unwrap_err(), Failure::new(code::UNSUPPORTED_FORMAT, "?"));
}

#[test]
fn the_copy_reports_its_bytes_and_a_stop_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("tmp/disc/picked.bin");
    let bytes = vec![7u8; (3 << 20) + 5];
    let mut seen = Vec::new();
    copy_picked(Cursor::new(bytes.clone()), bytes.len() as u64, &target, &AtomicBool::new(false), &mut |d, t| seen.push((d, t))).unwrap();
    assert_eq!(fs::read(&target).unwrap(), bytes);
    assert_eq!(seen.last(), Some(&(bytes.len() as u64, bytes.len() as u64)));
    assert!(seen.windows(2).all(|w| w[0].0 < w[1].0));

    let stopped = dir.path().join("tmp/disc/stopped.bin");
    let failure = copy_picked(Cursor::new(bytes), 0, &stopped, &AtomicBool::new(true), &mut |_, _| {}).unwrap_err();
    assert_eq!(failure.code, code::CANCELLED);
    assert!(!stopped.exists());
}

#[test]
fn the_bar_is_split_between_work_and_transfer() {
    assert_eq!(share(0, 100, 0, 85), 0.0);
    assert_eq!(share(100, 100, 0, 85), 85.0);
    assert_eq!(share(50, 100, 85, 100), 92.5);
    assert_eq!(share(5, 0, 10, 20), 10.0);
    assert_eq!(share(300, 100, 0, 100), 100.0);
}

#[test]
fn the_copy_leaves_room_in_the_bar_only_for_an_archive() {
    assert_eq!(copy_share(["disc.cue", "disc.bin"]), 100);
    assert!(copy_share(["Disc.7Z"]) < 100);
    assert!(copy_share(["disc.zip"]) < 100);
}
