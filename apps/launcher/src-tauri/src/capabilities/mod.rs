mod constants;
mod types;

use constants::{ANDROID, ANDROID_OS, DESKTOP, PLATFORM_KEY_SEPARATOR};
pub use types::Capabilities;

pub fn capabilities_for(platform: &str) -> Capabilities {
    match platform.split(PLATFORM_KEY_SEPARATOR).next() {
        Some(ANDROID_OS) => ANDROID,
        _ => DESKTOP,
    }
}

#[cfg(test)]
mod tests;
