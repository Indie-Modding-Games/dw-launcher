use std::fs;
use std::path::Path;

use super::yaml::Node;
use crate::failure::{code, Failure, Result};

/// The sound keys a species.yaml may give a file (the game's AssetsSpeciesSounds.hpp).
pub const SOUND_KEYS: [&str; 13] = ["sleep", "happy", "scolded", "refuse", "complain", "cry", "charge", "attack", "step", "eat", "hit", "fall", "poop"];
const LIKE_KEY: &str = "like";
/// The game's limits for one sound file (SpeciesSounds.hpp).
pub const MAX_SOUND_BYTES: u64 = 1024 * 1024;
const MAX_SOUND_SECONDS: f64 = 10.0;
const RATES: std::ops::RangeInclusive<u32> = 8000..=48000;
const OPUS_RATE: f64 = 48000.0;
const OGG_PAGE: &[u8; 4] = b"OggS";
const OPUS_HEAD: &[u8; 8] = b"OpusHead";
const PAGE_HEADER: usize = 27;
const MAX_ID_PART: usize = 64;

fn invalid(key: &str, reason: &str) -> Failure {
    Failure::new(code::SPECIES_INVALID, format!("sounds.{key}:{reason}"))
}

fn is_name_part(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_ID_PART && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// What the Opus head of an Ogg file says: its channels, pre-skip and the rate it was recorded at.
struct OpusHead {
    channels: u8,
    pre_skip: u64,
    rate: u32,
}

fn opus_head(bytes: &[u8]) -> Option<OpusHead> {
    let segments = usize::from(*bytes.get(PAGE_HEADER - 1)?);
    let head = bytes.get(PAGE_HEADER + segments..)?;
    if !bytes.starts_with(OGG_PAGE) || !head.starts_with(OPUS_HEAD) || head.len() < 16 {
        return None;
    }
    Some(OpusHead { channels: head[9], pre_skip: u64::from(u16::from_le_bytes([head[10], head[11]])), rate: u32::from_le_bytes([head[12], head[13], head[14], head[15]]) })
}

/// The granule position of the last Ogg page: the stream's length in 48 kHz frames.
fn last_granule(bytes: &[u8]) -> Option<u64> {
    let at = bytes.windows(OGG_PAGE.len()).rposition(|w| w == OGG_PAGE)?;
    let granule = bytes.get(at + 6..at + 14)?;
    Some(u64::from_le_bytes(granule.try_into().ok()?))
}

fn check_file(root: &Path, key: &str, file: &str) -> Result<()> {
    let stem = file.strip_suffix(".ogg").ok_or_else(|| invalid(key, "not-ogg"))?;
    if !stem.split('/').all(is_name_part) {
        return Err(invalid(key, "bad-name"));
    }
    let path = root.join(file);
    let size = fs::metadata(&path).map_err(|_| invalid(key, "missing"))?.len();
    if size > MAX_SOUND_BYTES {
        return Err(invalid(key, "too-big"));
    }
    let bytes = fs::read(&path)?;
    let head = opus_head(&bytes).filter(|h| h.channels == 1 || h.channels == 2).ok_or_else(|| invalid(key, "not-opus"))?;
    if head.rate != 0 && !RATES.contains(&head.rate) {
        return Err(invalid(key, "bad-rate"));
    }
    let frames = last_granule(&bytes).and_then(|g| g.checked_sub(head.pre_skip)).ok_or_else(|| invalid(key, "not-opus"))?;
    if frames as f64 / OPUS_RATE > MAX_SOUND_SECONDS {
        return Err(invalid(key, "too-long"));
    }
    Ok(())
}

/// Checks species.yaml `sounds`: known keys, `like` a base species id and every file an Ogg Opus
/// file in the folder within the game's limits.
pub fn check(root: &Path, definition: &Node) -> Result<()> {
    let Some(sounds) = definition.get("sounds") else {
        return Ok(());
    };
    let Node::Map(entries) = sounds else {
        return Err(invalid("", "not-a-map"));
    };
    for (key, value) in entries {
        let text = value.text().unwrap_or_default();
        if key == LIKE_KEY {
            if !is_name_part(text) {
                return Err(invalid(key, "bad-shape"));
            }
        } else if !SOUND_KEYS.contains(&key.as_str()) {
            return Err(invalid(key, "unknown"));
        } else {
            check_file(root, key, text)?;
        }
    }
    Ok(())
}
