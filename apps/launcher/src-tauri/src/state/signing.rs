use tauri::AppHandle;

use crate::verify;

const UPDATER_PLUGIN: &str = "updater";
const PUBLIC_KEY_FIELD: &str = "pubkey";

// None in a development build, which then refuses every update.
pub fn public_key_text(app: &AppHandle) -> Option<String> {
    app.config().plugins.0.get(UPDATER_PLUGIN)?.get(PUBLIC_KEY_FIELD)?.as_str().map(str::to_string)
}

pub fn public_key(app: &AppHandle) -> Option<minisign_verify::PublicKey> {
    verify::public_key(&public_key_text(app)?)
}
