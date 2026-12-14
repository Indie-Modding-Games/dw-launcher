use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::*;
use crate::auto_update::LastCheck;
use crate::graphics_step::GraphicsStep;
use crate::launch::GraphicsFlags;
use crate::releases::UpdateChannel;

#[test]
fn settings_round_trip_and_fall_back() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    assert_eq!(Settings::load_from(&file), Settings::default());
    let settings = Settings {
        language: "en".into(),
        disc_source: Some("/discs/game.cue".into()),
        ..Settings::default()
    };
    settings.save_to(&file).unwrap();
    assert_eq!(Settings::load_from(&file), settings);
    fs::write(&file, r#"{"language":"xx","check_updates":false}"#).unwrap();
    let read = Settings::load_from(&file);
    assert_eq!(read.language, "");
    assert!(!read.check_updates);
    assert_eq!(read.repository, DEFAULT_REPOSITORY);
    // Settings written before the automatic updates existed turn them on.
    assert!(read.auto_update_launcher && read.auto_update_game);
    let saved = Settings { auto_update_game: false, last_check: Some(LastCheck::checked(5, None, None)), ..Settings::default() };
    saved.save_to(&file).unwrap();
    assert_eq!(Settings::load_from(&file), saved);
}

#[test]
fn manual_launch_options_default_to_auto_and_ignore_bad_lines() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    assert_eq!(Settings::load_from(&file).launch_mode, LaunchMode::Auto);
    fs::write(&file, r#"{"launch_mode":"wrong","language":"es","compatibility_mode":true}"#).unwrap();
    let hand_edited = Settings::load_from(&file);
    assert_eq!(hand_edited.launch_mode, LaunchMode::Auto);
    assert_eq!(hand_edited.language, "es", "a bad mode must not reset the other settings");
    assert!(hand_edited.compatibility_mode);
    fs::write(&file, r#"{"launch_mode":3,"language":"es"}"#).unwrap();
    assert_eq!(Settings::load_from(&file).language, "es");

    let saved = Settings {
        launch_mode: LaunchMode::Skip,
        extra_args: "  --compatible   --foo  ".into(),
        extra_env: "# a comment\nVK_DRIVER_FILES=/x/y.json\nBAD-NAME=1\nNOEQUAL\nGOOD= a = b \n".into(),
        ..Settings::default()
    };
    saved.save_to(&file).unwrap();
    assert!(fs::read_to_string(&file).unwrap().contains(r#""launch_mode": "skip""#));
    let read = Settings::load_from(&file);
    assert_eq!(read.launch_mode, LaunchMode::Skip);
    assert_eq!(read.game_args(), ["--compatible", "--foo"]);
    let env = read.game_env();
    assert_eq!(env.len(), 2, "{env:?}");
    assert_eq!(env[0].0.to_string_lossy(), "VK_DRIVER_FILES");
    assert_eq!(env[0].1.to_string_lossy(), "/x/y.json");
    assert_eq!(env[1].0.to_string_lossy(), "GOOD");
    assert_eq!(env[1].1.to_string_lossy(), "a = b");

    let many = Settings { extra_args: "x ".repeat(40), extra_env: "A=1\n".repeat(40), ..Settings::default() };
    assert_eq!(many.game_args().len(), 32);
    assert_eq!(many.game_env().len(), 32);
}

#[test]
fn the_graphics_step_is_kept_and_an_unknown_one_reads_as_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let saved = Settings { graphics_step: GraphicsStep::Compatible, graphics_step_gpu: "GPU | 1.0".into(), ..Settings::default() };
    saved.save_to(&file).unwrap();
    let read = Settings::load_from(&file);
    assert_eq!(read.graphics_step, GraphicsStep::Compatible);
    assert_eq!(read.graphics_step_gpu, "GPU | 1.0");
    fs::write(&file, r#"{"graphics_step": "quantum", "language": "es"}"#).unwrap();
    let read = Settings::load_from(&file);
    assert_eq!(read.graphics_step, GraphicsStep::Card);
    assert_eq!(read.language, "es", "the rest is still read");
}

#[test]
fn each_graphics_switch_sets_its_own_flag() {
    let mut settings = Settings::default();
    settings.set_graphics_switch(GraphicsSwitch::LowPerformance, true);
    assert_eq!(settings.graphics_flags(), GraphicsFlags { low_performance: true, ..Default::default() });
    settings.set_graphics_switch(GraphicsSwitch::Compatibility, true);
    settings.set_graphics_switch(GraphicsSwitch::LowPerformance, false);
    assert_eq!(settings.graphics_flags(), GraphicsFlags { compatibility: true, ..Default::default() });
    let named: GraphicsSwitch = serde_json::from_str(r#""low-performance""#).unwrap();
    assert_eq!(named, GraphicsSwitch::LowPerformance);
    assert!(serde_json::from_str::<GraphicsSwitch>(r#""rdna2-safe""#).is_err());
}

#[test]
fn fields_from_a_newer_launcher_survive_a_save() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, r#"{"language":"ko","future_switch":true,"future_table":{"a":[1,2]}}"#).unwrap();
    let read = Settings::load_from(&file);
    assert_eq!(read.language, "ko");
    Settings { check_updates: false, ..read }.save_to(&file).unwrap();
    let again: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(again["future_switch"], true);
    assert_eq!(again["future_table"]["a"][1], 2);
    assert_eq!(again["check_updates"], false);

    fs::write(&file, r#"{"language":"es","rdna2_safe_mode":true}"#).unwrap();
    let dropped = Settings::load_from(&file);
    assert_eq!(dropped.graphics_flags(), GraphicsFlags::default(), "the removed switch adds no flag");
    dropped.save_to(&file).unwrap();
    assert!(fs::read_to_string(&file).unwrap().contains(r#""rdna2_safe_mode": true"#));
}

#[test]
fn a_new_install_leaves_the_language_to_the_system_and_a_saved_one_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    // No settings file, or one without a language: not chosen yet, English until it is.
    let new = Settings::load_from(&file);
    assert_eq!(new.language, "");
    assert_eq!(new.language_or_fallback(), FALLBACK_LANGUAGE);
    fs::write(&file, r#"{"check_updates":true}"#).unwrap();
    assert_eq!(Settings::load_from(&file).language, "");
    // Every supported language survives a load; the ones an older launcher saved too.
    for code in LANGUAGES {
        fs::write(&file, format!(r#"{{"language":"{code}"}}"#)).unwrap();
        let read = Settings::load_from(&file);
        assert_eq!(read.language, code);
        assert_eq!(read.language_or_fallback(), code);
    }
    // An unknown or regional code is not a choice: asked again.
    for code in ["pt-BR", "EN", "zh-Hans", "zh-Hant", "xx"] {
        fs::write(&file, format!(r#"{{"language":"{code}"}}"#)).unwrap();
        assert_eq!(Settings::load_from(&file).language, "", "{code}");
    }
    assert!(is_language("es") && is_language("ja") && is_language("zh_hant") && !is_language(""));
    assert!(is_language("uk") && is_language("vi") && is_language("pt_pt") && is_language("fil"));
    assert!(is_language("el") && is_language("sr") && is_language("th") && is_language("ar"));
}

#[test]
fn a_new_install_is_stable_and_an_older_one_stays_testing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    // No settings file: a new install.
    assert_eq!(Settings::load_from(&file).update_channel, UpdateChannel::Stable);
    // A file written before the channels existed: a tester of the first builds.
    fs::write(&file, r#"{"language":"en","check_updates":true}"#).unwrap();
    assert_eq!(Settings::load_from(&file).update_channel, UpdateChannel::Testing);
    // Either choice survives a save and a load.
    for channel in [UpdateChannel::Stable, UpdateChannel::Testing] {
        let saved = Settings { update_channel: channel, ..Settings::default() };
        saved.save_to(&file).unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains(&format!("\"update_channel\": \"{channel}\"")));
        assert_eq!(Settings::load_from(&file), saved);
    }
    fs::write(&file, r#"{"update_channel":"testing"}"#).unwrap();
    assert_eq!(Settings::load_from(&file).update_channel, UpdateChannel::Testing);
}

#[test]
fn the_android_options_start_cautious_and_survive_a_save() {
    use crate::graphics_preset::{Applied, GraphicsMode, Preset};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    // A settings file from before them: no automatic start, packs downloaded on notice, graphics follow the phone.
    fs::write(&file, r#"{"language":"en"}"#).unwrap();
    let old = Settings::load_from(&file);
    assert!(!old.android.auto_start && old.android.download_on_notice);
    assert_eq!((old.android.graphics_mode, old.android.graphics_applied.clone()), (GraphicsMode::Auto, None));
    let chosen = Settings {
        android: AndroidSettings {
            auto_start: true,
            download_on_notice: false,
            graphics_mode: GraphicsMode::Light,
            graphics_applied: Some(Applied { fingerprint: "x".into(), mode: GraphicsMode::Light, preset: Preset::Light }),
            ..AndroidSettings::default()
        },
        ..Settings::default()
    };
    chosen.save_to(&file).unwrap();
    assert!(fs::read_to_string(&file).unwrap().contains("\"graphics_mode\": \"light\""));
    assert_eq!(Settings::load_from(&file), chosen);
}

#[test]
fn the_release_server_is_the_builds_never_a_saved_one() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, r#"{"api_base":"https://api.github.com","language":"en"}"#).unwrap();
    let read = Settings::load_from(&file);
    assert_eq!(read.api_base, DEFAULT_API_BASE);
    assert_eq!(read.language, "en");
    Settings { api_base: "http://127.0.0.1:1".into(), ..read }.save_to(&file).unwrap();
    assert!(!fs::read_to_string(&file).unwrap().contains("api_base"));
    assert!(DEFAULT_API_BASE.starts_with("https://"));
}

#[test]
fn windows_keeps_the_data_out_of_the_roaming_profile() {
    let roaming = Some(PathBuf::from(r"C:\Users\p\AppData\Roaming"));
    let local = Some(PathBuf::from(r"C:\Users\p\AppData\Local"));
    let windows = default_data_folder_for(true, roaming.clone(), local.clone());
    assert_eq!(windows, local.clone().unwrap().join("indie-modding-games").join("dwe"));
    assert_eq!(default_data_folder_for(true, roaming.clone(), None), roaming.clone().unwrap().join("indie-modding-games").join("dwe"));
    let unix = Some(PathBuf::from("/home/p/.local/share"));
    assert_eq!(default_data_folder_for(false, unix.clone(), unix.clone()), PathBuf::from("/home/p/.local/share/indie-modding-games/dwe"));
    if cfg!(not(windows)) {
        assert_eq!(default_data_folder(), game_data_folder());
    }
}

const FILE_OF_AN_OLDER_LAUNCHER: &str = r#"{
  "data_folder": "/games/dwe",
  "language": "es",
  "check_updates": false,
  "auto_update_launcher": true,
  "auto_update_game": false,
  "update_channel": "testing",
  "last_check": null,
  "repository": "Indie-Modding-Games/dw-engine",
  "disc_source": "/discs/game.cue",
  "compatibility_mode": true,
  "low_performance_mode": false,
  "launch_mode": "skip",
  "graphics_step": "compatible",
  "graphics_step_gpu": "GPU | 1.0",
  "extra_args": "--foo",
  "extra_env": "A=1",
  "old_beta_key_removed": true,
  "packs_applied": {
    "game_version": "0.9.0",
    "packs_version": "0.9.1"
  },
  "packs_previous": {
    "game_version": "0.9.0",
    "packs_version": "0.9.0"
  },
  "auto_start": true,
  "download_on_notice": false,
  "graphics_mode": "balanced",
  "graphics_applied": {
    "fingerprint": "mali|g710",
    "mode": "balanced",
    "preset": "balanced"
  },
  "future_switch": true
}"#;

#[test]
fn a_file_written_before_the_android_group_reads_and_saves_byte_for_byte() {
    use crate::android_content::PacksApplied;
    use crate::graphics_preset::{GraphicsMode, Preset};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    fs::write(&file, FILE_OF_AN_OLDER_LAUNCHER).unwrap();
    let read = Settings::load_from(&file);
    assert_eq!(read.android.packs_applied, Some(PacksApplied { game_version: "0.9.0".into(), packs_version: "0.9.1".into() }));
    assert_eq!(read.android.packs_previous.as_ref().map(|p| p.packs_version.as_str()), Some("0.9.0"));
    assert!(read.android.auto_start && !read.android.download_on_notice);
    assert_eq!(read.android.graphics_mode, GraphicsMode::Balanced);
    assert_eq!(read.android.graphics_applied.as_ref().map(|a| a.preset), Some(Preset::Balanced));
    assert_eq!(read.unknown.keys().collect::<Vec<_>>(), ["future_switch"], "the android keys are not unknown ones");
    read.save_to(&file).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), FILE_OF_AN_OLDER_LAUNCHER);
}
