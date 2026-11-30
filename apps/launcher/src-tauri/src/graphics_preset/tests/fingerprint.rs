use crate::graphics_preset::test_support::{inner, outer, screen};
use crate::graphics_preset::*;

#[test]
fn the_same_screen_turned_sideways_is_the_same_screen() {
    let mali = fingerprint(GpuFamily::Mali, "Mali-G710", (1, 4), &inner());
    assert_eq!(mali, "Mali|Mali-G710|vk1.4|Inner|2208x1840");
    assert_ne!(mali, fingerprint(GpuFamily::Mali, "Mali-G710", (1, 4), &outer()));
    assert_eq!(mali, fingerprint(GpuFamily::Mali, "Mali-G710", (1, 4), &screen(1840, 2208, 701, true)));
}

#[test]
fn the_settings_are_written_on_a_first_run_and_when_the_phone_or_the_choice_changes() {
    let mali = fingerprint(GpuFamily::Mali, "Mali-G710", (1, 4), &inner());
    let folded = fingerprint(GpuFamily::Mali, "Mali-G710", (1, 4), &outer());
    let done = Applied { fingerprint: mali.clone(), mode: GraphicsMode::Auto, preset: Preset::High };
    assert!(needs_write(None, GraphicsMode::Auto, Preset::High, &mali));
    assert!(!needs_write(Some(&done), GraphicsMode::Auto, Preset::High, &mali));
    assert!(needs_write(Some(&done), GraphicsMode::Auto, Preset::High, &folded));
    let manual = Applied { fingerprint: mali.clone(), mode: GraphicsMode::Light, preset: Preset::Light };
    assert!(!needs_write(Some(&manual), GraphicsMode::Light, Preset::Light, &folded));
    assert!(needs_write(Some(&manual), GraphicsMode::Balanced, Preset::Balanced, &mali));
    assert!(needs_write(Some(&manual), GraphicsMode::Auto, Preset::Light, &mali));
}
