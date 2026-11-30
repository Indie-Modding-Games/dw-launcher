use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};

pub mod code;
pub mod detail;
mod feature;

pub use feature::Feature;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct Failure {
    pub code: &'static str,
    pub detail: String,
}

impl Failure {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into() }
    }

    pub fn cancelled() -> Self {
        Self::new(code::CANCELLED, "")
    }

    pub fn busy() -> Self {
        Self::new(code::BUSY, "")
    }

    pub fn game_running() -> Self {
        Self::new(code::GAME_RUNNING, "")
    }

    pub fn unsupported(feature: Feature) -> Self {
        Self::new(code::UNSUPPORTED, feature.detail())
    }

    pub fn io(detail: impl Into<String>) -> Self {
        Self::new(code::IO, detail)
    }
}

pub fn stop_if_cancelled(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::SeqCst) {
        return Err(Failure::cancelled());
    }
    Ok(())
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Failure::new(code::IO, error.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Failure>;
