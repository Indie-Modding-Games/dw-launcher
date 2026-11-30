use std::fs;

use crate::failure::code;
use crate::reports::list::created;
use crate::reports::test_support::report;
use crate::reports::{list, zip_report, Report};

#[test]
fn lists_newest_first_with_date_size_and_count() {
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), "20261129-090000-route", &[("state.yaml", "a")]);
    report(dir.path(), "20261130-141502-pewter_city", &[("state.yaml", "abc"), ("log.txt", "de")]);
    fs::write(dir.path().join("stray.txt"), "x").unwrap();
    let found = list(dir.path());
    assert_eq!(found.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["20261130-141502-pewter_city", "20261129-090000-route"]);
    assert_eq!(found[0], Report { name: found[0].name.clone(), created: "2026-11-30 14:15:02".into(), bytes: 5, files: 2 });
}

#[test]
fn no_folder_or_no_reports_is_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    assert!(list(&dir.path().join("missing")).is_empty());
    assert!(list(dir.path()).is_empty());
    assert_eq!(zip_report(dir.path(), dir.path(), None).unwrap_err().code, code::NO_REPORTS);
}

#[test]
fn a_name_that_is_not_the_folder_of_a_report_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), "20261130-141502-a", &[("state.yaml", "x")]);
    let cache = tempfile::tempdir().unwrap();
    for bad in ["", ".", "..", "../x", "a/b", "a\\b", "C:x"] {
        assert_eq!(zip_report(dir.path(), cache.path(), Some(bad)).unwrap_err().code, code::IO, "{bad}");
    }
    assert_eq!(zip_report(dir.path(), cache.path(), Some("20261130-000000-none")).unwrap_err().code, code::NO_REPORTS);
}

#[test]
fn a_folder_not_named_by_the_game_has_no_date() {
    assert_eq!(created("mine"), "");
    assert_eq!(created("2026113x-141502-a"), "");
    assert_eq!(created("20261130-141502"), "2026-11-30 14:15:02");
}
