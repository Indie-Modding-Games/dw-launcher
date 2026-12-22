use std::fs;
use std::io::{Cursor, Read};

use super::*;
use crate::settings::Settings;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";
const JPEG: &[u8] = &[0xff, 0xd8, 0xff, 0xe0, 1, 2];
const WEBP: &[u8] = b"RIFF\x10\0\0\0WEBPVP8 ";

fn custom_wallpaper() -> (tempfile::TempDir, WallpaperStore, Appearance) {
    let dir = tempfile::tempdir().unwrap();
    let store = WallpaperStore::new(dir.path());
    (dir, store, Appearance { wallpaper: CUSTOM_WALLPAPER.into(), ..Appearance::default() })
}

#[test]
fn a_new_install_shows_the_default_theme_with_no_wallpaper() {
    let appearance = Settings::default().appearance;
    assert_eq!(appearance.theme, DEFAULT_THEME);
    assert!(appearance.accent.is_empty() && appearance.wallpaper.is_empty());
    assert!(appearance.is_default() && appearance.is_valid());
}

#[test]
fn the_chosen_look_survives_a_save_and_a_default_one_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    Settings::default().save_to(&file).unwrap();
    assert!(!fs::read_to_string(&file).unwrap().contains("appearance"));
    let look = Appearance { theme: "midnight".into(), accent: "rose".into(), wallpaper: "aurora".into(), dim: 55, blur: 12 };
    let settings = Settings { appearance: look.clone(), ..Settings::default() };
    settings.save_to(&file).unwrap();
    assert_eq!(Settings::load_from(&file).appearance, look);
}

#[test]
fn a_look_chosen_before_the_default_changed_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    for theme in ["system", "dark", "light"] {
        fs::write(&file, format!(r#"{{"appearance":{{"theme":"{theme}","accent":"rose","wallpaper":"","dim":0,"blur":0}}}}"#)).unwrap();
        let read = Settings::load_from(&file);
        assert_eq!((read.appearance.theme.as_str(), read.appearance.accent.as_str()), (theme, "rose"));
    }
    fs::write(&file, r#"{"language":"es"}"#).unwrap();
    assert_eq!(Settings::load_from(&file).appearance.theme, DEFAULT_THEME);
}

#[test]
fn the_window_starts_in_the_tone_of_its_theme() {
    let tone = |theme: &str, system_is_light| Appearance { theme: theme.into(), ..Appearance::default() }.first_tone(system_is_light);
    let css = |theme: &str| {
        let sheet = fs::read_to_string(format!("{}/../ui/css/themes/{theme}.css", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let hex = sheet.split("--bg: #").nth(1).unwrap()[..6].to_string();
        let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        (part(0), part(2), part(4))
    };
    for theme in [DEFAULT_THEME, "dark", "light", "sakura"] {
        assert_eq!(tone(theme, false), css(theme), "{theme}");
    }
    assert_eq!((tone("system", true), tone("system", false)), (css("light"), css("dark")));
    assert_eq!(tone("a-theme-added-later", true), css("dark"));
}

#[test]
fn a_bad_saved_look_falls_back_to_the_default_and_keeps_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    for bad in [r#"{"theme":"Not A Name"}"#, r#"{"theme":"dark","dim":300}"#, r#"{"theme":"dark","blur":41}"#, r#""dark""#] {
        fs::write(&file, format!(r#"{{"language":"es","appearance":{bad}}}"#)).unwrap();
        let read = Settings::load_from(&file);
        assert_eq!(read.appearance, Appearance::default(), "{bad}");
        assert_eq!(read.language, "es");
    }
}

#[test]
fn only_well_formed_names_and_ranges_are_taken() {
    let dir = tempfile::tempdir().unwrap();
    let store = WallpaperStore::new(dir.path());
    let ok = Appearance { theme: "high-contrast".into(), ..Appearance::default() };
    assert_eq!(ok.clone().checked(&store).unwrap(), ok);
    for bad in [
        Appearance { theme: String::new(), ..Appearance::default() },
        Appearance { accent: "../x".into(), ..Appearance::default() },
        Appearance { wallpaper: "a".repeat(33), ..Appearance::default() },
        Appearance { dim: MAX_DIM + 1, ..Appearance::default() },
        Appearance { blur: MAX_BLUR + 1, ..Appearance::default() },
    ] {
        assert!(bad.checked(&store).is_err());
    }
}

#[test]
fn a_custom_wallpaper_needs_its_copy() {
    let (_dir, store, custom) = custom_wallpaper();
    assert_eq!(custom.clone().checked(&store).unwrap_err().code, crate::failure::code::MISSING_FILE);
    store.store(Cursor::new(PNG), "a.png").unwrap();
    assert!(custom.checked(&store).is_ok());
}

#[test]
fn a_missing_wallpaper_file_shows_the_theme_background() {
    let (_dir, store, custom) = custom_wallpaper();
    store.store(Cursor::new(JPEG), "a.jpg").unwrap();
    let shown = custom.shown(&store);
    assert_eq!(shown.appearance.wallpaper, CUSTOM_WALLPAPER);
    assert!(!shown.wallpaper_missing && shown.wallpaper_stamp.is_some());
    fs::remove_file(store.path()).unwrap();
    let shown = custom.shown(&store);
    assert!(shown.appearance.wallpaper.is_empty() && shown.wallpaper_missing);
    assert_eq!(store.data_url().unwrap_err().code, crate::failure::code::MISSING_FILE);
    let builtin = Appearance { wallpaper: "dunes".into(), ..Appearance::default() };
    assert!(!builtin.shown(&store).wallpaper_missing);
}

#[test]
fn the_copy_is_kept_when_the_source_moves() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("photo.webp");
    fs::write(&source, WEBP).unwrap();
    let store = WallpaperStore::new(&dir.path().join("launcher"));
    assert_eq!(store.store(fs::File::open(&source).unwrap(), "photo.webp").unwrap(), ImageKind::Webp);
    fs::remove_file(&source).unwrap();
    assert!(store.data_url().unwrap().starts_with("data:image/webp;base64,"));
    store.remove().unwrap();
    store.remove().unwrap();
    assert!(!store.exists());
}

#[test]
fn an_image_over_the_cap_is_refused_and_one_at_the_cap_is_taken() {
    let dir = tempfile::tempdir().unwrap();
    let store = WallpaperStore::new(dir.path());
    let at_cap = PNG.chain(std::io::repeat(0).take(MAX_WALLPAPER_BYTES - PNG.len() as u64));
    assert_eq!(store.store(at_cap, "big.png").unwrap(), ImageKind::Png);
    let over = PNG.chain(std::io::repeat(0).take(MAX_WALLPAPER_BYTES));
    assert_eq!(store.store(over, "huge.png").unwrap_err().code, crate::failure::code::IMAGES_TOO_BIG);
    assert_eq!(fs::metadata(store.path()).unwrap().len(), MAX_WALLPAPER_BYTES, "the earlier copy stays");
}

#[test]
fn a_file_that_is_no_image_is_refused_and_a_broken_copy_reads_as_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let store = WallpaperStore::new(dir.path());
    let code = store.store(Cursor::new(b"GIF89a"), "anim.gif").unwrap_err().code;
    assert_eq!(code, crate::failure::code::WALLPAPER_UNREADABLE);
    assert!(!store.exists());
    fs::write(store.path(), b"broken").unwrap();
    assert_eq!(store.data_url().unwrap_err().code, crate::failure::code::WALLPAPER_UNREADABLE);
}
