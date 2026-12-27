mod file;
pub mod keys;
mod types;
mod yaml;

pub use file::{read_file, write_file};
pub use types::Value;
pub use yaml::{merge_settings, read_setting, yaml_entries};

#[cfg(test)]
mod tests;
