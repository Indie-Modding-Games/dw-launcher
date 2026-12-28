pub mod addons;
pub mod appearance;
pub mod android;
pub mod android_content;
pub mod auto_update;
pub mod autostart;
pub mod beta_key;
pub mod capabilities;
pub mod chunked_io;
pub mod content;
pub mod crash;
pub mod custom_images;
pub mod diagnosis;
pub mod disc;
pub mod events;
pub mod expansions;
pub mod extras;
pub mod failure;
pub mod game_flags;
pub mod game_interface;
pub mod game_settings;
pub mod graphics_preset;
pub mod graphics_step;
pub mod launch;
pub mod layout;
pub mod links;
pub mod log;
pub mod manifest;
pub mod pak;
pub mod program_answer;
pub mod releases;
pub mod reports;
pub mod safe_zip;
pub mod settings;
pub mod species;
pub mod store;
pub mod system_check;
#[cfg(all(test, unix))]
mod test_programs;
pub mod updates;
pub mod verify;

mod addon_commands;
mod blocking;
mod commands;
mod expansion_commands;
mod games;
mod image_commands;
mod platform;
mod species_commands;
mod state;

use std::path::Path;

use platform::{LauncherUpdate, Startup};
use settings::Settings;
pub use state::AppState;

pub const SAFE_MODE_FLAG: &str = "--safe-mode";

const CONTENT_TYPE: &str = "Content-Type";
const CONTENT_SECURITY_POLICY: &str = "Content-Security-Policy";
const ADDON_HEADERS: [(&str, &str); 3] = [("X-Content-Type-Options", "nosniff"), ("Cache-Control", "no-store"), ("Referrer-Policy", "no-referrer")];

fn serve_addon(app: &tauri::AppHandle, path: &str) -> tauri::http::Response<Vec<u8>> {
    use tauri::Manager;
    let state = app.state::<AppState>();
    let store = addons::AddonStore::new(&state.data_folder());
    let safe_mode = state.addons.safe_mode();
    let served = addons::protocol::serve(path, |id| store.active(id, safe_mode).map(|_| store.folder(id)));
    let mut response = tauri::http::Response::builder().status(served.status).header(CONTENT_TYPE, served.content_type);
    for (name, value) in ADDON_HEADERS {
        response = response.header(name, value);
    }
    if let Some(csp) = served.csp {
        response = response.header(CONTENT_SECURITY_POLICY, csp);
    }
    response.body(served.body).expect("a response with plain headers")
}

// Removed once, on a thread of its own so the window never waits on the keyring.
fn forget_old_beta_key(settings: &mut Settings) {
    if beta_key::BUILT_IN.is_none() || settings.old_beta_key_removed {
        return;
    }
    settings.old_beta_key_removed = true;
    if let Err(failure) = settings.save() {
        log_line!("the settings were not saved: {}", failure.detail);
    }
    std::thread::spawn(|| beta_key::remove_stored(&beta_key::Keyring));
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = startup_state();
    let platform = platform::current();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init());
    platform
        .plugins(builder)
        .register_uri_scheme_protocol(addons::protocol::SCHEME, |ctx, request| serve_addon(ctx.app_handle(), request.uri().path()))
        .manage(state)
        .invoke_handler(command_handler())
        .setup(move |app| {
            log_line!("dwe-launcher {} starting", app.package_info().version);
            platform.setup(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the launcher window opens")
        .run(on_event);
}

/// The settings, the log and the add-on state of this run: safe mode, or the last run's crash.
fn startup_state() -> AppState {
    let mut settings = Settings::load();
    log::open(&settings.data_folder());
    forget_old_beta_key(&mut settings);
    let safe_mode = std::env::args().any(|a| a == SAFE_MODE_FLAG);
    let addon_store = addons::AddonStore::new(&settings.data_folder());
    addon_store.clean_staging();
    let (run_marker, crashed) = match Settings::file().and_then(|f| f.parent().map(Path::to_path_buf)) {
        Some(folder) => {
            let (marker, crashed) = addons::RunMarker::create(&folder);
            (Some(marker), crashed && addon_store.any_enabled())
        }
        None => (None, false),
    };
    if safe_mode {
        log_line!("safe mode: no add-on is loaded");
    } else if crashed {
        log_line!("the last run did not end cleanly while add-ons were on");
    }
    AppState::new(settings, addons::Runtime::new(safe_mode, crashed), run_marker)
}

fn command_handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::status::status,
        commands::status::background,
        commands::updates::check_updates,
        commands::install::install_disc,
        commands::install::reextract,
        commands::install::install_documents,
        commands::install::convert_content,
        commands::updates::update_game,
        commands::updates::rollback_game,
        commands::tasks::cancel,
        commands::play::play,
        commands::settings::set_language,
        commands::settings::set_check_updates,
        commands::settings::set_data_folder,
        commands::reports::open_logs,
        commands::crash::last_session,
        commands::crash::set_crash_reports,
        commands::launcher_update::install_launcher_update,
        commands::launcher_update::restart_launcher,
        commands::settings::set_auto_update,
        commands::settings::set_graphics_switch,
        commands::settings::set_launch_options,
        commands::settings::reset_graphics_step,
        commands::game_interface::set_game_interface,
        commands::appearance::set_appearance,
        commands::appearance::set_wallpaper_file,
        commands::appearance::remove_wallpaper,
        commands::appearance::wallpaper_image,
        commands::requirements::check_system,
        commands::requirements::open_driver_page,
        commands::install::delete_content,
        commands::packs::check_packs,
        commands::packs::update_packs,
        commands::packs::rollback_packs,
        commands::extras::sync_extras,
        commands::phone_graphics::set_graphics_mode,
        commands::autostart::set_auto_start,
        commands::autostart::set_download_on_notice,
        commands::reports::list_reports,
        commands::reports::share_report,
        commands::reports::share_logs,
        commands::autostart::auto_start,
        commands::autostart::auto_start_cancel,
        addon_commands::addons_list,
        addon_commands::addon_inspect,
        addon_commands::addon_install,
        addon_commands::addon_set_enabled,
        addon_commands::addon_uninstall,
        addon_commands::addons_safe_mode,
        addon_commands::addons_dismiss_crash,
        addon_commands::addon_call,
        image_commands::images_overview,
        image_commands::images_prepare,
        image_commands::images_inspect,
        image_commands::images_apply,
        image_commands::images_assign,
        image_commands::images_reset,
        image_commands::images_thumbnail,
        image_commands::images_set_enabled,
        image_commands::images_remove_all,
        image_commands::images_export,
        species_commands::species_list,
        species_commands::species_install,
        species_commands::species_set_enabled,
        species_commands::species_move,
        species_commands::species_remove,
        expansion_commands::expansions_list,
        expansion_commands::expansion_install,
        expansion_commands::expansion_set_enabled,
        expansion_commands::expansion_move,
        expansion_commands::expansion_remove,
        expansion_commands::expansions_restore,
    ]
}

fn on_event(app: &tauri::AppHandle, event: tauri::RunEvent) {
    if let tauri::RunEvent::Exit = event {
        use tauri::Manager;
        let state = app.state::<AppState>();
        if let Some(marker) = &state.run_marker {
            marker.clear();
        }
        platform::current().install_pending_launcher(&state);
    }
}
