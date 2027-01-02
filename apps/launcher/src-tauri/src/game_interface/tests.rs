use std::fs;
use std::path::Path;

use super::*;
use crate::game_settings::merge_settings;

fn picked(interface: Interface, settings: &str) -> String {
    merge_settings(settings, &setting_for(interface))
}

const PRESETTING: [PresetFor; 2] = [PresetFor::WhoNeverPicked, PresetFor::EverybodyOnce];
const RULES: [PresetFor; 3] = [PresetFor::Nobody, PresetFor::WhoNeverPicked, PresetFor::EverybodyOnce];

#[test]
fn the_new_one_is_the_default_until_the_player_picks_another() {
    for settings in ["", "language: es\n", "ui_skin: pixel\n"] {
        assert_eq!(kept_choice(PRESET_FOR, settings), None, "{settings}");
        assert!(needs_preset(PRESET_FOR, true, settings), "{settings}");
    }
    let classic = picked(Interface::Classic, "");
    assert_eq!(kept_choice(PRESET_FOR, &classic), Some(Shown::Classic));
    assert!(!needs_preset(PRESET_FOR, true, &classic));
}

#[test]
fn nobody_is_preset_when_the_rule_is_nobody() {
    for settings in ["", "language: es\n", "ui_skin: pixel\n"] {
        assert_eq!(kept_choice(PresetFor::Nobody, settings), Some(Shown::Classic), "{settings}");
        assert!(!needs_preset(PresetFor::Nobody, true, settings), "{settings}");
    }
}

#[test]
fn a_player_who_never_chose_gets_the_new_interface_once() {
    let fresh = "language: es\nfullscreen: true\n";
    for rule in PRESETTING {
        assert!(needs_preset(rule, true, ""), "{rule:?}");
        assert!(needs_preset(rule, true, fresh), "{rule:?}");
        let preset = picked(Interface::New, fresh);
        assert_eq!(preset, "language: es\nfullscreen: true\nui_addon: modern\n");
        assert!(!needs_preset(rule, true, &preset), "{rule:?}");
    }
}

#[test]
fn a_game_without_the_new_interface_is_never_preset() {
    for rule in RULES {
        assert!(!needs_preset(rule, false, ""), "{rule:?}");
        assert!(!needs_preset(rule, false, "ui_skin: pixel\n"), "{rule:?}");
    }
}

#[test]
fn a_look_of_the_classic_one_keeps_it_only_when_the_rule_says_so() {
    for skin in ["original", "pixel", "devvago", "legacy", "new"] {
        let settings = format!("language: es\nui_skin: {skin}\n");
        assert_eq!(kept_choice(PresetFor::WhoNeverPicked, &settings), Some(Shown::Classic), "{skin}");
        assert!(!needs_preset(PresetFor::WhoNeverPicked, true, &settings), "{skin}");
        assert!(needs_preset(PresetFor::EverybodyOnce, true, &settings), "{skin}");
    }
}

#[test]
fn everybody_gets_it_once_and_going_back_to_the_classic_stays() {
    let rule = PresetFor::EverybodyOnce;
    let preset = picked(Interface::New, "ui_skin: pixel\n");
    assert_eq!(kept_choice(rule, &preset), Some(Shown::New));
    let back = picked(Interface::Classic, &preset);
    assert_eq!(back, "ui_skin: pixel\nui_addon: default\n");
    assert_eq!(kept_choice(rule, &back), Some(Shown::Classic));
    assert!(!needs_preset(rule, true, &back));
}

#[test]
fn an_interface_picked_in_the_game_wins() {
    let picks = [("ui_addon: default\n", Shown::Classic), ("ui_skin: pixel\nui_addon: modern\n", Shown::New), ("ui_addon: my-own-ui\n", Shown::Other)];
    for rule in RULES {
        for (settings, shown) in picks {
            assert_eq!(kept_choice(rule, settings), Some(shown), "{rule:?} {settings}");
            assert!(!needs_preset(rule, true, settings), "{rule:?} {settings}");
        }
    }
}

#[test]
fn an_empty_key_is_no_choice() {
    assert_eq!(kept_choice(PresetFor::WhoNeverPicked, "ui_addon: \"\"\nui_skin:\n"), None);
}

#[test]
fn a_pick_only_changes_its_own_line() {
    let settings = "language: es\r\nui_skin: pixel\r\nui_addon: modern\r\nmusic_volume: 0.5\r\n";
    let back = picked(Interface::Classic, settings);
    assert_eq!(back, "language: es\r\nui_skin: pixel\r\nui_addon: default\r\nmusic_volume: 0.5\r\n");
    assert_eq!(picked(Interface::New, &back), settings);
}

fn package(dir: &Path, declared: Option<&str>, pack: Option<&str>) {
    if let Some(text) = declared {
        fs::write(dir.join(UI_ADDONS_FILE), text).unwrap();
    }
    if let Some(path) = pack {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, b"pack").unwrap();
    }
}

#[test]
fn the_package_has_to_declare_the_new_interface_and_bring_its_pack() {
    let cases = [
        (Some("default\nmodern\n"), Some("packs/ui_modern.pak"), true),
        (Some("modern\r\n"), Some("packs/ui_modern/pack.yaml"), true),
        (Some("modern\n"), Some("dwe-game.app/Contents/Resources/packs/ui_modern.pak"), true),
        (Some("modern\n"), None, false),
        (Some("default\n"), Some("packs/ui_modern.pak"), false),
        (Some("modernish\n"), Some("packs/ui_modern.pak"), false),
        (None, Some("packs/ui_modern.pak"), false),
        (None, None, false),
    ];
    for (declared, pack, brought) in cases {
        let dir = tempfile::tempdir().unwrap();
        package(dir.path(), declared, pack);
        assert_eq!(brings_new_interface(dir.path()), brought, "{declared:?} {pack:?}");
    }
}
