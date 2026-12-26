use base64::Engine;
use dwe_launcher::extras::ContentKey;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};

pub const CHUNK: usize = 1024 * 1024;

pub fn content_key(bytes: &[u8; 32]) -> ContentKey {
    ContentKey::parse(&base64::engine::general_purpose::STANDARD.encode(bytes)).unwrap()
}

/// What the content repository's script does to a package.
pub fn seal(plain: &[u8], package: &str, key: &[u8; 32]) -> Vec<u8> {
    let prefix = [0, 1, 2, 3, 4, 5, 6];
    let header = [b"DWES", &[1, package.len() as u8][..], package.as_bytes(), &prefix].concat();
    let cipher = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key).unwrap());
    let chunks: Vec<&[u8]> = if plain.is_empty() { vec![&[]] } else { plain.chunks(CHUNK).collect() };
    let mut sealed = header.clone();
    for (counter, chunk) in chunks.iter().enumerate() {
        let last = u8::from(counter + 1 == chunks.len());
        let nonce = [&prefix[..], &(counter as u32).to_be_bytes(), &[last]].concat();
        let mut data = chunk.to_vec();
        cipher.seal_in_place_append_tag(Nonce::try_assume_unique_for_key(&nonce).unwrap(), Aad::from(&header), &mut data).unwrap();
        sealed.extend(data);
    }
    sealed
}
