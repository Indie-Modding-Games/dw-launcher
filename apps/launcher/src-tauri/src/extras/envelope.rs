use std::io::{Read, Write};

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};

use super::ContentKey;
use crate::failure::{code, Failure, Result};

const MAGIC: &[u8] = b"DWES";
const FORMAT: u8 = 1;
const PREFIX_BYTES: usize = 7;
const TAG_BYTES: usize = 16;
const CHUNK_BYTES: usize = 1024 * 1024;
const NONCE_BYTES: usize = 12;

fn refused(package: &str, why: &str) -> Failure {
    Failure::new(code::BAD_SIGNATURE, format!("{package}: {why}"))
}

/// Fills `buffer` as far as the reader goes.
fn read_chunk(sealed: &mut impl Read, buffer: &mut Vec<u8>) -> Result<()> {
    buffer.clear();
    sealed.take((CHUNK_BYTES + TAG_BYTES) as u64).read_to_end(buffer)?;
    Ok(())
}

fn nonce(prefix: &[u8], counter: u32, last: bool) -> Nonce {
    let mut bytes = [0u8; NONCE_BYTES];
    bytes[..PREFIX_BYTES].copy_from_slice(prefix);
    bytes[PREFIX_BYTES..PREFIX_BYTES + 4].copy_from_slice(&counter.to_be_bytes());
    bytes[NONCE_BYTES - 1] = u8::from(last);
    Nonce::assume_unique_for_key(bytes)
}

/// Decrypts `package`'s file (AES-256-GCM in 1 MiB chunks, the STREAM construction). What was
/// written before a failure must be thrown away: a cut file is only noticed at its end.
pub fn open(mut sealed: impl Read, plain: &mut impl Write, package: &str, key: &ContentKey) -> Result<()> {
    let named = [MAGIC, &[FORMAT, package.len() as u8], package.as_bytes()].concat();
    let mut header = vec![0u8; named.len() + PREFIX_BYTES];
    sealed.read_exact(&mut header).map_err(|_| refused(package, "too short"))?;
    if !header.starts_with(&named) {
        return Err(refused(package, "another package or format"));
    }
    let prefix = &header[named.len()..];
    let cipher = UnboundKey::new(&AES_256_GCM, key.bytes()).map(LessSafeKey::new).map_err(|_| refused(package, "bad key"))?;

    let (mut chunk, mut next) = (Vec::with_capacity(CHUNK_BYTES + TAG_BYTES), Vec::with_capacity(CHUNK_BYTES + TAG_BYTES));
    read_chunk(&mut sealed, &mut chunk)?;
    for counter in 0..=u32::MAX {
        read_chunk(&mut sealed, &mut next)?;
        let last = next.is_empty();
        let opened = cipher.open_in_place(nonce(prefix, counter, last), Aad::from(&header), &mut chunk);
        plain.write_all(opened.map_err(|_| refused(package, "it does not decrypt"))?)?;
        if last {
            return Ok(());
        }
        std::mem::swap(&mut chunk, &mut next);
    }
    Err(refused(package, "too long"))
}
