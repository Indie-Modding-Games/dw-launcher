use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use crate::failure::{Failure, Result};

const CHUNK_BYTES: usize = 1 << 20;

pub fn create_file(path: &Path) -> Result<File> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(File::create(path)?)
}

/// Copies `reader` into a new file at `destination`, taking what it writes from `budget`; `over` is
/// the failure once the budget runs out.
pub fn copy_limited(reader: &mut (impl Read + ?Sized), destination: &Path, budget: &mut u64, over: impl Fn() -> Failure) -> Result<()> {
    let mut out = create_file(destination)?;
    copy_chunks(reader, &mut out, |chunk| {
        *budget = budget.checked_sub(chunk.len() as u64).ok_or_else(&over)?;
        Ok(())
    })
}

pub fn for_each_chunk(reader: &mut (impl Read + ?Sized), mut each: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
    let mut buffer = vec![0u8; CHUNK_BYTES];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            return Ok(());
        }
        each(&buffer[..read])?;
    }
}

pub fn copy_chunks(reader: &mut (impl Read + ?Sized), out: &mut impl Write, mut each: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
    for_each_chunk(reader, |chunk| {
        each(chunk)?;
        out.write_all(chunk)?;
        Ok(())
    })
}

pub fn sha256_hex(reader: &mut (impl Read + ?Sized), mut each: impl FnMut(&[u8]) -> Result<()>) -> Result<String> {
    let mut hash = Sha256::new();
    for_each_chunk(reader, |chunk| {
        each(chunk)?;
        hash.update(chunk);
        Ok(())
    })?;
    Ok(hex(&hash.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unlimited(_: &[u8]) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::failure::{code, Failure};

    #[test]
    fn a_copy_hands_every_chunk_and_stops_at_the_first_refusal() {
        let mut out = Vec::new();
        copy_chunks(&mut &b"abc"[..], &mut out, unlimited).unwrap();
        assert_eq!(out, b"abc");
        let refused = copy_chunks(&mut &b"abc"[..], &mut Vec::new(), |_| Err(Failure::cancelled()));
        assert_eq!(refused.unwrap_err().code, code::CANCELLED);
    }

    #[test]
    fn the_hash_is_lowercase_hex() {
        let digest = sha256_hex(&mut &b"abc"[..], unlimited).unwrap();
        assert_eq!(digest, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
