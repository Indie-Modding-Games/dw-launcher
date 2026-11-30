mod install;
mod launcher;
mod play;
mod updates;

use tauri::{AppHandle, Builder, Wry};

use super::{AutoStart, PhoneGraphicsPreset, Sharing, Startup, TeamPacks};

pub type PendingLauncher = (tauri_plugin_updater::Update, Vec<u8>);

pub struct DesktopPlatform;

impl AutoStart for DesktopPlatform {}
impl PhoneGraphicsPreset for DesktopPlatform {}
impl Sharing for DesktopPlatform {}
impl TeamPacks for DesktopPlatform {}

impl Startup for DesktopPlatform {
    fn plugins(&self, builder: Builder<Wry>) -> Builder<Wry> {
        builder.plugin(tauri_plugin_updater::Builder::new().build())
    }

    fn setup(&self, _app: &AppHandle) {}
}
