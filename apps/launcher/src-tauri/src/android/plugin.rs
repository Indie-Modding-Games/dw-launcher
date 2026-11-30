use serde::de::DeserializeOwned;
use serde::Serialize;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Wry};

use super::contract::{GAME_PACKAGE, PLUGIN_CLASS, PLUGIN_NAME};
use crate::failure::{detail, Failure, Result};

struct Handle(PluginHandle<Wry>);

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new(PLUGIN_NAME)
        .setup(|app, api| {
            let handle = api.register_android_plugin(GAME_PACKAGE, PLUGIN_CLASS)?;
            app.manage(Handle(handle));
            Ok(())
        })
        .build()
}

pub(super) fn plugin_call<T: DeserializeOwned>(app: &AppHandle, command: &str, args: impl Serialize) -> Result<T> {
    run(app, command, args).ok_or_else(|| Failure::io(detail::NO_PLUGIN))?.map_err(|e| Failure::io(format!("{command}: {e}")))
}

pub(super) fn run<T: DeserializeOwned>(app: &AppHandle, command: &str, args: impl Serialize) -> Option<std::result::Result<T, String>> {
    let handle = app.try_state::<Handle>()?;
    Some(handle.0.run_mobile_plugin(command, args).map_err(|e| e.to_string()))
}
