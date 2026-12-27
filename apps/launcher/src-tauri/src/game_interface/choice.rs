use super::constants::{CLASSIC_ID, NEW_ID, UI_SKIN};
use super::{Interface, PresetFor, Shown};
use crate::game_settings::{keys, read_setting, yaml_entries, Value};

/// What the player already chose, from the game's settings.yaml. The game writes `ui_addon` and `ui_skin` only after a
/// pick, so a file without them is of somebody who never chose; whether a look of the classic interface counts as
/// choosing it is the rule's.
pub fn kept_choice(rule: PresetFor, settings: &str) -> Option<Shown> {
    match read_setting(settings, keys::UI_ADDON).as_deref() {
        Some(NEW_ID) => Some(Shown::New),
        Some(CLASSIC_ID) => Some(Shown::Classic),
        Some(_) => Some(Shown::Other),
        None => match rule {
            PresetFor::Nobody => Some(Shown::Classic),
            PresetFor::WhoNeverPicked => read_setting(settings, UI_SKIN).map(|_| Shown::Classic),
            PresetFor::EverybodyOnce => None,
        },
    }
}

/// The preset writes `ui_addon`, so it happens once and any later pick stays.
pub fn needs_preset(rule: PresetFor, offered: bool, settings: &str) -> bool {
    offered && kept_choice(rule, settings).is_none()
}

pub fn setting_for(interface: Interface) -> Vec<(&'static str, String)> {
    let id = match interface {
        Interface::New => NEW_ID,
        Interface::Classic => CLASSIC_ID,
    };
    yaml_entries(vec![(keys::UI_ADDON, Value::Text(id))])
}
