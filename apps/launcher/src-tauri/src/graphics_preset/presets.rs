use serde::de::value::{Error as ValueError, StrDeserializer};
use serde::de::IntoDeserializer;
use serde::Deserialize;

use super::constants::{BALANCED, HIGH, LIGHT};
use super::{GraphicsMode, Preset, PresetOptions, Suggestion};
use crate::game_settings::{keys, yaml_entries, Value};

impl Preset {
    fn options(self) -> &'static PresetOptions {
        match self {
            Preset::High => &HIGH,
            Preset::Balanced => &BALANCED,
            Preset::Light => &LIGHT,
        }
    }

    pub fn values(self) -> Vec<(&'static str, Value)> {
        use Value::{Bool, Int, Text};
        let options = self.options();
        vec![
            (keys::SHADOWS, Text(options.shadows)),
            (keys::ENHANCED_LIGHTING, Bool(options.enhanced_lighting)),
            (keys::VIVID_COLORS, Bool(options.vivid_colors)),
            (keys::SCENERY_QUALITY, Text(options.scenery_quality)),
            (keys::ANTIALIASING, Bool(options.antialiasing)),
            (keys::TEXTURE_FILTER, Text(options.texture_filter)),
            (keys::HD_SCENERY, Bool(options.hd_scenery)),
            (keys::FPS_LIMIT, Int(options.fps_limit)),
            (keys::LOW_POWER, Bool(options.low_power)),
        ]
    }
}

pub fn settings_values(preset: Preset) -> Vec<(&'static str, String)> {
    yaml_entries(preset.values())
}

impl GraphicsMode {
    pub fn parse(text: &str) -> Option<Self> {
        let id: StrDeserializer<ValueError> = text.into_deserializer();
        Self::deserialize(id).ok()
    }

    pub fn preset(self, suggestion: Suggestion) -> Preset {
        match self {
            Self::Auto => suggestion.preset,
            Self::High => Preset::High,
            Self::Balanced => Preset::Balanced,
            Self::Light => Preset::Light,
        }
    }
}
