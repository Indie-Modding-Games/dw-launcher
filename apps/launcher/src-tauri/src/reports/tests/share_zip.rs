use std::fs;
use std::time::Duration;

use crate::failure::code;
use crate::reports::test_support::{entries, entry_text, report, share_file};
use crate::reports::{clear_shared, list, zip_logs, zip_report, LOGS_ZIP, SHARE_KEEP};

#[test]
fn zips_the_chosen_report_under_a_name_of_its_own_and_drops_only_the_old_zips() {
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), "20261130-141502-a", &[("state.yaml", "map: a"), ("sub/log.txt", "line")]);
    let cache = tempfile::tempdir().unwrap();
    let old = share_file(cache.path(), "old.zip", SHARE_KEEP + Duration::from_secs(5));
    let recent = share_file(cache.path(), "recent.zip", Duration::from_secs(30));
    let (name, zip) = zip_report(dir.path(), cache.path(), None).unwrap();
    assert_eq!(name, "20261130-141502-a");
    assert_eq!(zip.parent().unwrap(), cache.path().join("reports"), "directly inside the share folder");
    assert!(zip.file_name().unwrap().to_string_lossy().starts_with("20261130-141502-a."));
    assert!(!old.exists(), "an old zip goes");
    assert!(recent.exists(), "a share that may still be read stays");
    // A second share of the same report does not overwrite the first.
    std::thread::sleep(Duration::from_millis(5));
    let (_, again) = zip_report(dir.path(), cache.path(), None).unwrap();
    assert_ne!(again, zip);
    assert!(zip.is_file() && again.is_file());
    assert_eq!(entries(&zip), ["20261130-141502-a/state.yaml", "20261130-141502-a/sub/log.txt"]);
    assert_eq!(entry_text(&zip, "20261130-141502-a/sub/log.txt"), "line");
}

#[test]
fn zips_the_files_of_the_logs_folder_into_the_share_folder() {
    let logs = tempfile::tempdir().unwrap();
    fs::write(logs.path().join("launcher.log"), "one").unwrap();
    fs::write(logs.path().join("game.log"), "two").unwrap();
    fs::create_dir_all(logs.path().join("sub")).unwrap();
    fs::write(logs.path().join("sub/deep.log"), "no").unwrap();
    let cache = tempfile::tempdir().unwrap();
    // An old report's zip goes; a stray folder or one that is not ours is not kept either.
    let old = share_file(cache.path(), "20261130-141502-a.123.zip", SHARE_KEEP + Duration::from_secs(5));
    fs::create_dir_all(cache.path().join("reports/stray")).unwrap();
    let zip = zip_logs(logs.path(), cache.path()).unwrap();
    assert_eq!(zip.parent().unwrap(), cache.path().join("reports"));
    assert!(zip.file_name().unwrap().to_string_lossy().starts_with(&format!("{LOGS_ZIP}.")));
    assert!(!old.exists() && !cache.path().join("reports/stray").exists());
    assert_eq!(fs::read_dir(cache.path().join("reports")).unwrap().count(), 1);
    assert_eq!(entries(&zip), ["logs/game.log", "logs/launcher.log"]);
    assert_eq!(entry_text(&zip, "logs/launcher.log"), "one");
}

#[test]
fn no_logs_is_not_an_empty_zip() {
    let cache = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(zip_logs(empty.path(), cache.path()).unwrap_err().code, code::NO_LOGS);
    assert_eq!(zip_logs(&empty.path().join("missing"), cache.path()).unwrap_err().code, code::NO_LOGS);
    assert!(!cache.path().join("reports").exists(), "nothing is created for nothing");
}

#[test]
fn clear_shared_deletes_the_old_zips_and_keeps_the_recent_ones() {
    let cache = tempfile::tempdir().unwrap();
    let old = share_file(cache.path(), "a.1.zip", SHARE_KEEP + Duration::from_secs(60));
    let recent = share_file(cache.path(), "b.2.zip", Duration::from_secs(60));
    clear_shared(cache.path());
    assert!(!old.exists() && recent.exists());
    // No share folder is no error and creates nothing.
    let empty = tempfile::tempdir().unwrap();
    clear_shared(empty.path());
    assert!(!empty.path().join("reports").exists());
}

#[cfg(unix)]
#[test]
fn a_zip_that_fails_half_way_is_removed() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), "20261130-141502-a", &[("a.yaml", "x"), ("b.yaml", "y")]);
    let locked = dir.path().join("20261130-141502-a/b.yaml");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&locked).is_ok() {
        return;
    }
    let cache = tempfile::tempdir().unwrap();
    assert_eq!(zip_report(dir.path(), cache.path(), None).unwrap_err().code, code::IO);
    assert_eq!(fs::read_dir(cache.path().join("reports")).unwrap().count(), 0, "no half-written zip stays");
}

#[cfg(unix)]
#[test]
fn a_link_is_not_a_report_and_is_not_followed_into_the_zip() {
    use std::os::unix::fs::symlink;
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("secret.txt"), "secret").unwrap();
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), "20261130-141502-a", &[("state.yaml", "x")]);
    symlink(outside.path(), dir.path().join("20261130-150000-link")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    // The link is neither listed, nor picked by name, nor the newest.
    assert_eq!(list(dir.path()).len(), 1);
    assert_eq!(zip_report(dir.path(), cache.path(), Some("20261130-150000-link")).unwrap_err().code, code::NO_REPORTS);
    // A link inside a report is left out of its zip.
    symlink(outside.path().join("secret.txt"), dir.path().join("20261130-141502-a/secret.txt")).unwrap();
    symlink(outside.path(), dir.path().join("20261130-141502-a/dir")).unwrap();
    let (_, zip) = zip_report(dir.path(), cache.path(), None).unwrap();
    assert_eq!(entries(&zip), ["20261130-141502-a/state.yaml"]);
}
