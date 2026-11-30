mod constants;
mod folders;
mod language;
mod launch_mode;
mod launch_options;
mod model;
mod paths;
mod persistence;
mod types;

pub use constants::{API_BASE_ENV, DEFAULT_API_BASE, DEFAULT_REPOSITORY, FALLBACK_LANGUAGE, LANGUAGES, PLACEHOLDER_GATEWAY};
pub use folders::{default_data_folder, default_data_folder_for, game_data_folder};
pub use language::is_language;
pub use model::Settings;
pub use types::{AndroidSettings, GraphicsSwitch, LaunchMode};

#[cfg(test)]
mod tests;
