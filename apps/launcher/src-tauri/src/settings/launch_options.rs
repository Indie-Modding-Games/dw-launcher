use std::ffi::OsString;

use super::constants::{MAX_ARG_BYTES, MAX_EXTRA_ARGS, MAX_EXTRA_ENV, MAX_VALUE_BYTES};
use super::{GraphicsSwitch, Settings};
use crate::launch::GraphicsFlags;

const ENV_COMMENT: char = '#';
const ENV_SEPARATOR: char = '=';

impl Settings {
    pub fn graphics_flags(&self) -> GraphicsFlags {
        GraphicsFlags {
            compatibility: self.compatibility_mode,
            low_performance: self.low_performance_mode,
            vulkan13: false,
        }
    }

    pub fn set_graphics_switch(&mut self, switch: GraphicsSwitch, enabled: bool) {
        match switch {
            GraphicsSwitch::Compatibility => self.compatibility_mode = enabled,
            GraphicsSwitch::LowPerformance => self.low_performance_mode = enabled,
        }
    }

    // No shell reads these, so there is no quoting: each whitespace-separated word is one argument.
    pub fn game_args(&self) -> Vec<String> {
        self.extra_args
            .split_whitespace()
            .filter(|arg| arg.len() <= MAX_ARG_BYTES)
            .take(MAX_EXTRA_ARGS)
            .map(str::to_string)
            .collect()
    }

    pub fn game_env(&self) -> Vec<(OsString, OsString)> {
        self.extra_env
            .lines()
            .take(MAX_EXTRA_ENV + 1)
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() || line.starts_with(ENV_COMMENT) {
                    return None;
                }
                let (name, value) = line.split_once(ENV_SEPARATOR)?;
                let (name, value) = (name.trim(), value.trim());
                if !valid_env_name(name) || value.len() > MAX_VALUE_BYTES {
                    return None;
                }
                Some((OsString::from(name), OsString::from(value)))
            })
            .take(MAX_EXTRA_ENV)
            .collect()
    }
}

fn valid_env_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_') && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
