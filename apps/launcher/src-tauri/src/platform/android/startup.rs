use tauri::{AppHandle, Builder, Manager, Wry};

use super::sharing::clear_shared_cache;
use super::AndroidPlatform;
use crate::android;
use crate::android_content::{self, DirectStorage};
use crate::platform::Startup;
use crate::AppState;

#[cfg(debug_assertions)]
const SELFTEST_REQUEST: &str = "install-selftest.request";
#[cfg(debug_assertions)]
const SELFTEST_RESULT: &str = "install-selftest.txt";

// A previous set of packs that belongs to another build of the game goes.
fn drop_unusable_previous_packs(app: &AppHandle) {
    // The storage asks the game's build to the plugin: before the settings lock is taken.
    let storage = android_content::storage(app);
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock().unwrap();
    if storage.drop_unusable_previous_packs(settings.android.packs_previous.as_ref()) {
        settings.android.packs_previous = None;
        let _ = settings.save();
    }
}

// Debug builds: the request file holds one address (file:// or content://) of a disc image, installed as if picked;
// the outcome goes to the result file (scripts and tests only).
#[cfg(debug_assertions)]
fn install_selftest(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (data, cancel) = (state.data_folder(), state.cancel.clone());
    let request = data.join(SELFTEST_REQUEST);
    let Ok(uri) = std::fs::read_to_string(&request) else {
        return;
    };
    let _ = std::fs::remove_file(&request);
    let handle = app.clone();
    std::thread::spawn(move || {
        let started = std::time::Instant::now();
        let outcome = android_content::install_picked(&handle, &data, &cancel, &[uri.trim().to_string()]);
        let _ = std::fs::write(data.join(SELFTEST_RESULT), format!("{outcome:?} after {:?}\n", started.elapsed()));
    });
}

#[cfg(not(debug_assertions))]
fn install_selftest(_app: &AppHandle) {}

impl Startup for AndroidPlatform {
    fn plugins(&self, builder: Builder<Wry>) -> Builder<Wry> {
        builder.plugin(android::plugin())
    }

    // What the old two-app design left in files/ goes, and the game's process is watched (its lock file) so the page
    // knows when it ends.
    fn setup(&self, app: &AppHandle) {
        DirectStorage::new(android_content::files_folder(), None).tidy();
        android_content::watch_game(app.clone());
        clear_shared_cache();
        drop_unusable_previous_packs(app);
        install_selftest(app);
    }
}
