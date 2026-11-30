mod traits;
mod types;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;

#[cfg(target_os = "android")]
pub use android::{AndroidPlatform as Current, PendingLauncher};
#[cfg(not(target_os = "android"))]
pub use desktop::{DesktopPlatform as Current, PendingLauncher};
pub use traits::{AutoStart, GamePackage, Install, LauncherUpdate, PhoneGraphicsPreset, Play, Sharing, Startup, TeamPacks};
pub use types::{Installed, PlayCheck};

pub fn current() -> Current {
    Current
}
