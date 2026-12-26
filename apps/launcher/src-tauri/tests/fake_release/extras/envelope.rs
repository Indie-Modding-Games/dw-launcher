use dwe_launcher::extras::open;

use super::super::code;
use super::seal::{content_key, seal, CHUNK};

const KEY: [u8; 32] = [7; 32];
const HEADER: usize = 4 + 2 + 3 + 7;
const SEALED_CHUNK: usize = CHUNK + 16;

fn opened(sealed: &[u8], package: &str, key: &[u8; 32]) -> Result<Vec<u8>, &'static str> {
    let mut plain = Vec::new();
    open(sealed, &mut plain, package, &content_key(key)).map(|()| plain).map_err(|failure| failure.code)
}

/// The same bytes are in the content repository's tests: both sides write one format.
#[test]
fn the_content_repositorys_files_open() {
    let key: [u8; 32] = std::array::from_fn(|n| n as u8);
    let sealed: Vec<u8> = "445745530108636172645f617274000102030405061a01db7ee46a4d6beaa042e143e032c9cba24e6f37592b6e1344d7"
        .as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    assert_eq!(opened(&sealed, "card_art", &key).unwrap(), b"own content");
    assert_eq!(seal(b"own content", "card_art", &key), sealed);
}

#[test]
fn any_size_opens() {
    for size in [0, 1, CHUNK - 1, CHUNK, CHUNK + 1, 2 * CHUNK + 5] {
        let plain: Vec<u8> = (0..size).map(|n| (n % 251) as u8).collect();
        assert_eq!(opened(&seal(&plain, "art", &KEY), "art", &KEY).unwrap(), plain, "{size}");
    }
}

#[test]
fn a_changed_file_does_not_open() {
    let sealed = seal(&vec![1; 2 * CHUNK + 5], "art", &KEY);
    let refused = Err(code::BAD_SIGNATURE);
    assert_eq!(opened(&sealed, "art", &[8; 32]), refused, "another key");
    assert_eq!(opened(&sealed, "species", &KEY), refused, "another package's file");
    for at in [0, 4, HEADER - 1, HEADER, HEADER + SEALED_CHUNK, sealed.len() - 1] {
        let mut changed = sealed.clone();
        changed[at] ^= 1;
        assert_eq!(opened(&changed, "art", &KEY), refused, "byte {at}");
    }
    for length in [0, 3, HEADER, HEADER + SEALED_CHUNK, HEADER + 2 * SEALED_CHUNK, sealed.len() - 1] {
        assert_eq!(opened(&sealed[..length], "art", &KEY), refused, "cut at {length}");
    }
    let (first, second) = (HEADER..HEADER + SEALED_CHUNK, HEADER + SEALED_CHUNK..HEADER + 2 * SEALED_CHUNK);
    let swapped = [&sealed[..HEADER], &sealed[second.clone()], &sealed[first], &sealed[second.end..]].concat();
    assert_eq!(opened(&swapped, "art", &KEY), refused, "chunks swapped");
    assert_eq!(opened(&[&sealed[..], b"more"].concat(), "art", &KEY), refused, "something after the end");
}
