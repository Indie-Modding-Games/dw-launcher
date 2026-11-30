pub mod contract;

#[cfg(target_os = "android")]
mod app_env;
#[cfg(target_os = "android")]
mod app_info;
#[cfg(target_os = "android")]
mod device;
#[cfg(target_os = "android")]
mod launch;
#[cfg(target_os = "android")]
mod picked;
#[cfg(target_os = "android")]
mod plugin;
#[cfg(target_os = "android")]
mod share;
#[cfg(target_os = "android")]
mod types;

#[cfg(target_os = "android")]
pub use {
    app_env::{cache_dir, dwx_path, files_dir, game_available, program},
    app_info::{environment, game_app},
    device::{declared_vulkan, device_graphics, opened_by_game},
    launch::{bundled_game, play},
    picked::open_picked,
    plugin::plugin,
    share::share_file,
    types::{Environment, GameApp, PickedFile},
};
