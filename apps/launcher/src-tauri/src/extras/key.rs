use base64::Engine;
use sha2::{Digest, Sha256};

/// The key for one run, and the one a build carries (read when it is compiled).
pub const KEY_ENV: &str = "DWE_LAUNCHER_CONTENT_KEY";

/// None in a hand build, which then has no content of the team.
const BUILT_IN: Option<&str> = option_env!("DWE_LAUNCHER_CONTENT_KEY");

const KEY_BYTES: usize = 32;
const ID_LABEL: &[u8] = b"dwe-content-key-id\0";
const ID_BYTES: usize = 8;

#[derive(Clone)]
pub struct ContentKey([u8; KEY_BYTES]);

impl ContentKey {
    pub fn from_build() -> Option<Self> {
        let given = std::env::var(KEY_ENV).ok();
        given.as_deref().and_then(Self::parse).or_else(|| BUILT_IN.and_then(Self::parse))
    }

    pub fn parse(text: &str) -> Option<Self> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(text.trim()).ok()?;
        bytes.try_into().ok().map(Self)
    }

    /// Says which key a release was made with, without telling the key.
    pub fn id(&self) -> String {
        let hash = Sha256::new().chain_update(ID_LABEL).chain_update(self.0).finalize();
        hash[..ID_BYTES].iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub(super) fn bytes(&self) -> &[u8] {
        &self.0
    }
}
