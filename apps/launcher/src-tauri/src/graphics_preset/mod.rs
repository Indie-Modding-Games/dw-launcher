mod choose;
mod classify;
mod constants;
mod fingerprint;
mod presets;
mod types;

pub use choose::choose;
pub use classify::{gpu_family, gpu_model, screen_kind, vendor_id};
pub use constants::{ARM_VENDOR_ID, QUALCOMM_VENDOR_ID};
pub use fingerprint::{fingerprint, needs_write};
pub use presets::settings_values;
use types::PresetOptions;
pub use types::{Applied, GpuFamily, GraphicsMode, Preset, RawDevice, RawScreen, Reason, ScreenKind, Suggestion};

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
