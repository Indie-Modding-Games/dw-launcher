//! Which interface the game opens with: the new one (a UI addon of the team's packs) or the classic one, its own. The
//! game keeps the choice in its settings.yaml; the launcher only reads it and writes a new pick. `PRESET_FOR`
//! says whether somebody gets the new one without asking.

mod choice;
mod constants;
mod package;
mod types;

pub use choice::{kept_choice, needs_preset, setting_for};
pub use constants::{PRESET_FOR, UI_ADDONS_FILE};
pub use package::{brings_new_interface, declares_new_interface};
pub use types::{Interface, PresetFor, Shown};

#[cfg(test)]
mod tests;
