mod install;
mod launcher;
mod play;
mod updates;

use tauri::window::Color;
use tauri::{AppHandle, Builder, Manager, Theme, Wry};

use super::{AutoStart, PhoneGraphicsPreset, Sharing, Startup, TeamPacks};

use crate::AppState;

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

    fn setup(&self, app: &AppHandle) {
        let Some(window) = app.get_webview_window(play::MAIN_WINDOW) else { return };
        let system_is_light = matches!(window.theme(), Ok(Theme::Light));
        let (red, green, blue) = app.state::<AppState>().settings().appearance.first_tone(system_is_light);
        if let Err(error) = window.set_background_color(Some(Color(red, green, blue, 255))) {
            crate::log_line!("the window keeps its own background: {error}");
        }
    }
}
