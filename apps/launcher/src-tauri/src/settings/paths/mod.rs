#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;

#[cfg(target_os = "android")]
pub use android::{config_dir, default_data_folder, game_data_folder};
#[cfg(not(target_os = "android"))]
pub use desktop::{config_dir, default_data_folder, game_data_folder};
