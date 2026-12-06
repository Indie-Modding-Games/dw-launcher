//! The launcher's look: theme, accent and wallpaper (apps/docs/modules/apps/launcher.md, Appearance). Only the shape of
//! the names is checked here, so a theme added to the interface needs nothing on this side.
mod wallpaper;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::failure::{code, Failure, Result};

pub use wallpaper::{ImageKind, WallpaperStore, MAX_WALLPAPER_BYTES};

pub const SYSTEM_THEME: &str = "system";
pub const CUSTOM_WALLPAPER: &str = "custom";
pub const MAX_DIM: u8 = 100;
pub const MAX_BLUR: u8 = 40;
const MAX_NAME_BYTES: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Appearance {
    pub theme: String,
    // Empty: the theme's own accent.
    pub accent: String,
    // Empty: the theme's background; a built-in name, or CUSTOM_WALLPAPER for the player's image.
    pub wallpaper: String,
    pub dim: u8,
    pub blur: u8,
}

impl Default for Appearance {
    fn default() -> Self {
        Self { theme: SYSTEM_THEME.into(), accent: String::new(), wallpaper: String::new(), dim: 0, blur: 0 }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ShownAppearance {
    #[serde(flatten)]
    pub appearance: Appearance,
    // The player's image was chosen but its file is gone: the theme's background is shown instead.
    pub wallpaper_missing: bool,
    // Set while the player's image is kept; it changes with the image, so the interface knows its copy is stale.
    pub wallpaper_stamp: Option<String>,
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_NAME_BYTES && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn is_optional_name(text: &str) -> bool {
    text.is_empty() || is_name(text)
}

impl Appearance {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn is_valid(&self) -> bool {
        is_name(&self.theme) && is_optional_name(&self.accent) && is_optional_name(&self.wallpaper) && self.dim <= MAX_DIM && self.blur <= MAX_BLUR
    }

    pub fn checked(self, store: &WallpaperStore) -> Result<Self> {
        if !self.is_valid() {
            return Err(Failure::io(format!("appearance {self:?}")));
        }
        if self.wallpaper == CUSTOM_WALLPAPER && !store.exists() {
            return Err(Failure::new(code::MISSING_FILE, store.path().display().to_string()));
        }
        Ok(self)
    }

    pub fn shown(&self, store: &WallpaperStore) -> ShownAppearance {
        let custom = self.wallpaper == CUSTOM_WALLPAPER;
        let missing = custom && !store.exists();
        let mut appearance = self.clone();
        if missing {
            appearance.wallpaper.clear();
        }
        ShownAppearance { appearance, wallpaper_missing: missing, wallpaper_stamp: store.stamp() }
    }
}

// A hand-edited or newer file with a value this launcher does not take keeps every other setting.
pub fn lenient<'de, D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Appearance, D::Error> {
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value::<Appearance>(value).ok().filter(Appearance::is_valid).unwrap_or_default())
}

#[cfg(test)]
mod tests;
