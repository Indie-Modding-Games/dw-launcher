use super::constants::{FALLBACK_LANGUAGE, LANGUAGES};
use super::Settings;

pub fn is_language(code: &str) -> bool {
    LANGUAGES.contains(&code)
}

impl Settings {
    pub fn language_or_fallback(&self) -> &str {
        if self.language.is_empty() { FALLBACK_LANGUAGE } else { &self.language }
    }
}
