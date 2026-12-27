use super::PresetFor;

/// The switch: who gets the new interface without asking.
pub const PRESET_FOR: PresetFor = PresetFor::WhoNeverPicked;

/// The file of a package with the ids of the team's interfaces its game can open, one a line (docs/launcher.md).
pub const UI_ADDONS_FILE: &str = "UI_ADDONS";

/// The values of the game's `ui_addon` setting (apps/game/src/core/skins/UiAddonSetting.hpp).
pub(super) const NEW_ID: &str = "modern";
pub(super) const CLASSIC_ID: &str = "default";

/// The classic interface's look, which the game writes only once the player confirms one. Never written here.
pub(super) const UI_SKIN: &str = "ui_skin";

pub(super) const NEW_PACK: &str = "ui_modern";
