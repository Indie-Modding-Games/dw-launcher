//! The textures of a species model, read from the headers in its .glb without decoding them.

use serde_json::Value;

const GLB_HEADER_BYTES: usize = 12;
const CHUNK_HEADER_BYTES: usize = 8;
const JSON_CHUNK: u32 = 0x4E4F_534A;
const BIN_CHUNK: u32 = 0x004E_4942;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const PNG_HEADER_CHUNK: &[u8] = b"IHDR";

/// The width and height of each PNG image in the .glb's binary chunk, in order. Images in other
/// files or formats are left out, and a .glb that does not read has none: the game reports those.
pub fn png_sizes(glb: &[u8]) -> Vec<(u32, u32)> {
    let Some((json, bin)) = chunks(glb) else { return Vec::new() };
    let Ok(document) = serde_json::from_slice::<Value>(json) else { return Vec::new() };
    if !document["buffers"][0]["uri"].is_null() {
        return Vec::new();
    }
    let images = document["images"].as_array().map(Vec::as_slice).unwrap_or_default();
    images.iter().filter_map(|image| png_size(embedded(&document, bin, image)?)).collect()
}

fn embedded<'a>(document: &Value, bin: &'a [u8], image: &Value) -> Option<&'a [u8]> {
    let view = &document["bufferViews"][usize::try_from(image["bufferView"].as_u64()?).ok()?];
    if view["buffer"].as_u64() != Some(0) {
        return None;
    }
    let start = usize::try_from(view["byteOffset"].as_u64().unwrap_or(0)).ok()?;
    let length = usize::try_from(view["byteLength"].as_u64()?).ok()?;
    bin.get(start..start.checked_add(length)?)
}

fn chunks(glb: &[u8]) -> Option<(&[u8], &[u8])> {
    let json = chunk(glb, GLB_HEADER_BYTES, JSON_CHUNK)?;
    let bin = chunk(glb, GLB_HEADER_BYTES + CHUNK_HEADER_BYTES + json.len(), BIN_CHUNK)?;
    Some((json, bin))
}

fn chunk(glb: &[u8], at: usize, kind: u32) -> Option<&[u8]> {
    let length = usize::try_from(word(glb, at, u32::from_le_bytes)?).ok()?;
    if word(glb, at + 4, u32::from_le_bytes)? != kind {
        return None;
    }
    let start = at + CHUNK_HEADER_BYTES;
    glb.get(start..start.checked_add(length)?)
}

fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.get(..PNG_SIGNATURE.len())? != PNG_SIGNATURE || png.get(12..16)? != PNG_HEADER_CHUNK {
        return None;
    }
    Some((word(png, 16, u32::from_be_bytes)?, word(png, 20, u32::from_be_bytes)?))
}

fn word(bytes: &[u8], at: usize, read: fn([u8; 4]) -> u32) -> Option<u32> {
    bytes.get(at..at.checked_add(4)?)?.try_into().ok().map(read)
}
