use base64::Engine;
use minisign_verify::PublicKey;
use semver::Version;
use serde::Deserialize;

use crate::expansions::is_pack_id;
use crate::failure::{code, Failure, Result};
use crate::verify;

pub const CONTENT_MANIFEST_ASSET: &str = "content-manifest.json";
const FORMAT: u32 = 1;
/// The card disc's pack.
const NEEDS_CARDS: &str = "cards";

/// The payload travels as text: the gateway parses a small JSON file and writes it again.
#[derive(Deserialize)]
struct Signed {
    payload: String,
    signature: String,
}

#[derive(Deserialize)]
struct Header {
    format: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContentManifest {
    pub version: Version,
    /// Which content key it was made with (ContentKey::id).
    pub key: String,
    pub packages: Vec<Package>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Pack,
    Species,
    Expansion,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Package {
    pub id: String,
    pub kind: Kind,
    pub version: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
    pub signature: String,
    pub min_game: String,
    #[serde(default)]
    pub needs: Vec<String>,
    /// The packs of an expansion package, one folder each: its own id and what comes as part of it.
    #[serde(default)]
    pub packs: Vec<String>,
    pub unpacked: u64,
}

fn bad(what: impl std::fmt::Display) -> Failure {
    Failure::new(code::BAD_MANIFEST, format!("{CONTENT_MANIFEST_ASSET}: {what}"))
}

impl ContentManifest {
    pub fn parse(text: &str, key: &PublicKey) -> Result<Self> {
        let signed: Signed = serde_json::from_str(text).map_err(bad)?;
        let payload = base64::engine::general_purpose::STANDARD.decode(&signed.payload).map_err(bad)?;
        verify::check_signature_of(&payload, &signed.signature, key)?;
        let header: Header = serde_json::from_slice(&payload).map_err(bad)?;
        if header.format != FORMAT {
            return Err(bad("written for a newer launcher"));
        }
        let manifest: Self = serde_json::from_slice(&payload).map_err(bad)?;
        if let Some(package) = manifest.packages.iter().find(|package| !package.is_well_formed()) {
            return Err(bad(format!("package {:?}", package.id)));
        }
        Ok(manifest)
    }
}

/// Whether the game `version` is `min_game` or newer. A development build is newer than any.
pub fn reaches(version: &str, min_game: &str) -> bool {
    match (Version::parse(version), Version::parse(min_game)) {
        (Ok(version), Ok(wanted)) => version >= wanted,
        (Err(_), Ok(_)) => true,
        (_, Err(_)) => false,
    }
}

impl Package {
    fn is_well_formed(&self) -> bool {
        let packs = match self.kind {
            Kind::Expansion => self.packs.contains(&self.id),
            Kind::Unknown => true,
            _ => self.packs.is_empty(),
        };
        packs && self.packs.iter().chain([&self.id]).all(|id| is_pack_id(id)) && self.sha256.len() == 64
    }

    pub fn suits(&self, game_version: &str, has_cards: bool) -> bool {
        let met = |need: &String| need == NEEDS_CARDS && has_cards;
        self.kind != Kind::Unknown && reaches(game_version, &self.min_game) && self.needs.iter().all(met)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(min_game: &str, needs: &[&str]) -> serde_json::Value {
        serde_json::json!({ "id": "art", "kind": "pack", "version": "1.0.0", "file": "art-1.0.0.enc", "size": 1, "unpacked": 1,
            "sha256": "0".repeat(64), "signature": "", "min_game": min_game, "needs": needs })
    }

    fn signed(payload: &serde_json::Value) -> (String, PublicKey) {
        let payload = payload.to_string();
        let (public, signature) = verify::tests::sign(payload.as_bytes());
        let payload = base64::engine::general_purpose::STANDARD.encode(payload);
        (serde_json::json!({ "payload": payload, "signature": signature }).to_string(), verify::public_key(&public).unwrap())
    }

    fn payload(format: u32, package: serde_json::Value) -> serde_json::Value {
        serde_json::json!({ "format": format, "version": "1.2.0", "key": "00", "packages": [package] })
    }

    #[test]
    fn only_a_signed_manifest_of_a_known_format_is_read() {
        let (text, key) = signed(&payload(1, package("1.0.0", &[])));
        assert_eq!(ContentManifest::parse(&text, &key).unwrap().version, Version::new(1, 2, 0));
        let (_, other) = signed(&payload(1, package("1.0.0", &[])));
        assert_eq!(ContentManifest::parse(&text, &other).unwrap_err().code, code::BAD_SIGNATURE);
        let (text, key) = signed(&payload(2, package("1.0.0", &[])));
        assert_eq!(ContentManifest::parse(&text, &key).unwrap_err().code, code::BAD_MANIFEST);
        let with = |changes: serde_json::Value| {
            let mut package = package("1.0.0", &[]);
            package.as_object_mut().unwrap().extend(changes.as_object().unwrap().clone());
            let (text, key) = signed(&payload(1, package));
            ContentManifest::parse(&text, &key).map(|_| ()).map_err(|failure| failure.code)
        };
        assert_eq!(with(serde_json::json!({ "id": "../art" })), Err(code::BAD_MANIFEST));
        assert_eq!(with(serde_json::json!({ "kind": "expansion", "packs": ["art", "part"] })), Ok(()));
        for packs in [&["part"][..], &["art", "../part"], &[]] {
            assert_eq!(with(serde_json::json!({ "kind": "expansion", "packs": packs })), Err(code::BAD_MANIFEST), "{packs:?}");
        }
    }

    #[test]
    fn a_package_waits_for_its_game_and_for_what_it_needs() {
        let read = |min_game: &str, needs: &[&str]| serde_json::from_value::<Package>(package(min_game, needs)).unwrap();
        let preview = read("0.9.0-preview.12", &[]);
        assert!(preview.suits("0.9.0-preview.12", false) && preview.suits("0.9.0-preview.100", false) && preview.suits("0.9.0", false));
        assert!(!preview.suits("0.9.0-preview.9", false));
        assert!(preview.suits("dev", false), "a development build");
        assert!(!read("", &[]).suits("9.0.0", true), "held back");
        assert!(read("1.0.0", &["cards"]).suits("1.0.0", true) && !read("1.0.0", &["cards"]).suits("1.0.0", false));
        assert!(!read("1.0.0", &["something-new"]).suits("1.0.0", true));
        let mut unknown = package("1.0.0", &[]);
        unknown["kind"] = "music".into();
        assert!(!serde_json::from_value::<Package>(unknown).unwrap().suits("1.0.0", true));
    }
}
