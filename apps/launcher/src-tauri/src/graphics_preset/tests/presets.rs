use std::collections::HashMap;

use crate::game_settings::{merge_settings, Value};
use crate::graphics_preset::test_support::outer;
use crate::graphics_preset::*;

const PRESETS: [Preset; 3] = [Preset::High, Preset::Balanced, Preset::Light];

#[test]
fn the_high_preset_is_what_the_game_starts_with() {
    let high: HashMap<_, _> = Preset::High.values().into_iter().collect();
    assert_eq!(high["shadows"], Value::Text("sun"));
    assert_eq!(high["scenery_quality"], Value::Text("upscaled"));
    assert_eq!(high["texture_filter"], Value::Text("upscaled"));
    assert_eq!(high["antialiasing"], Value::Bool(true));
    assert_eq!(high["fps_limit"], Value::Int(0));
    let light: HashMap<_, _> = Preset::Light.values().into_iter().collect();
    assert_eq!((light["fps_limit"].clone(), light["low_power"].clone()), (Value::Int(30), Value::Bool(true)));
    for preset in PRESETS {
        assert_eq!(preset.values().len(), 9, "{preset:?}");
    }
}

#[test]
fn the_presets_match_the_documented_table() {
    let yaml = |preset: Preset| settings_values(preset).into_iter().map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join(" ");
    assert_eq!(yaml(Preset::High), "shadows=sun enhanced_lighting=true vivid_colors=true scenery_quality=upscaled antialiasing=true texture_filter=upscaled hd_scenery=true fps_limit=0 low_power=false");
    assert_eq!(yaml(Preset::Balanced), "shadows=round enhanced_lighting=true vivid_colors=true scenery_quality=smooth antialiasing=false texture_filter=smooth hd_scenery=true fps_limit=60 low_power=false");
    assert_eq!(yaml(Preset::Light), "shadows=round enhanced_lighting=false vivid_colors=false scenery_quality=smooth antialiasing=false texture_filter=nearest hd_scenery=false fps_limit=30 low_power=true");
}

#[test]
fn the_player_s_choice_beats_the_phone_s() {
    let suggestion = choose(GpuFamily::Adreno, "Adreno 740", &outer());
    assert_eq!(GraphicsMode::Auto.preset(suggestion), Preset::Balanced);
    assert_eq!(GraphicsMode::High.preset(suggestion), Preset::High);
    assert_eq!(GraphicsMode::Light.preset(suggestion), Preset::Light);
}

#[test]
fn the_mode_ids_are_the_serialized_names() {
    for (id, mode) in [("auto", GraphicsMode::Auto), ("high", GraphicsMode::High), ("balanced", GraphicsMode::Balanced), ("light", GraphicsMode::Light)] {
        assert_eq!(GraphicsMode::parse(id), Some(mode));
    }
    assert_eq!(GraphicsMode::parse("ultra"), None);
    assert_eq!(GraphicsMode::parse("Auto"), None);
    assert_eq!(GraphicsMode::parse(""), None);
}

#[test]
fn the_games_file_keeps_everything_but_the_preset_s_keys() {
    let before = "language: es\nshadows: off\n# the player's note\nui_scale: 1.25\nfps_limit: 60\n";
    let after = merge_settings(before, &settings_values(Preset::Light));
    assert!(after.starts_with("language: es\nshadows: round\n# the player's note\nui_scale: 1.25\nfps_limit: 30\n"), "{after}");
    assert!(after.contains("antialiasing: false\n") && after.ends_with("low_power: true\n"));
    assert_eq!(after.matches("shadows:").count(), 1);
    let once = merge_settings(before, &settings_values(Preset::High));
    assert_eq!(merge_settings(&once, &settings_values(Preset::High)), once);
}
