pub mod keys;
mod types;
mod yaml;

pub use types::Value;
pub use yaml::{merge_settings, yaml_entries};

#[cfg(test)]
mod tests;
