use super::*;

pub(super) const RECORD_VERSION_KEY: &str = "extractor_version";
pub(super) const RECORD_IMAGE_KEY: &str = "disc_image";
#[derive(Debug, Clone, PartialEq)]
pub struct InstallRecord {
    pub extractor_version: i32,
    pub image: PathBuf,
}
pub(super) fn unquote(text: &str) -> String {
    let text = text.trim();
    if let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(other) => out.push(other),
                    None => {}
                }
            } else {
                out.push(c);
            }
        }
        out
    } else if let Some(inner) = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        inner.replace("''", "'")
    } else {
        text.to_string()
    }
}

pub(super) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// The record of a content folder (the two keys the game writes); nothing without one.
pub fn read_record(content: &Path) -> Option<InstallRecord> {
    parse_record(&fs::read_to_string(content.join(INSTALL_RECORD)).ok()?)
}

/// The text of an `install.yaml` (the same one the game's content provider hands to the launcher on Android).
pub fn parse_record(text: &str) -> Option<InstallRecord> {
    let mut version = None;
    let mut image = PathBuf::new();
    for line in text.lines() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else { continue };
        match key.trim() {
            RECORD_VERSION_KEY => version = unquote(value).parse().ok(),
            RECORD_IMAGE_KEY => image = PathBuf::from(unquote(value)),
            _ => {}
        }
    }
    Some(InstallRecord { extractor_version: version?, image })
}

pub fn write_record(content: &Path, record: &InstallRecord) -> Result<()> {
    let text = format!(
        "# Written by the launcher when it read the player's disc; another extractor version reads it again.\n{RECORD_VERSION_KEY}: {}\n{RECORD_IMAGE_KEY}: {}\n",
        record.extractor_version,
        quote(&record.image.to_string_lossy())
    );
    crate::store::write_atomically(&content.join(INSTALL_RECORD), text.as_bytes())
}

/// Whether the installed content must be read again for a game whose dwx has this extractor
/// version: it has a base pack, but no record or one of another version.
pub fn is_outdated(content: &Path, extractor_version: Option<i32>) -> bool {
    record_is_outdated(has_base_pack(content), read_record(content), extractor_version)
}

/// `is_outdated` for content that is not on this disk's folder (Android: the provider's answer).
pub fn record_is_outdated(has_base: bool, record: Option<InstallRecord>, extractor_version: Option<i32>) -> bool {
    if !has_base {
        return false;
    }
    match (record, extractor_version) {
        (None, _) => true,
        (Some(record), Some(version)) => record.extractor_version != version,
        (Some(_), None) => false,
    }
}

