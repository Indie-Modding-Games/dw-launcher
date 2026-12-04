use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use base64::Engine;

use crate::failure::{code, Failure, Result};
use crate::settings::Settings;
use crate::store::write_atomically;

pub const MAX_WALLPAPER_BYTES: u64 = 20 * 1024 * 1024;
const FILE_NAME: &str = "wallpaper";
const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG_MAGIC: &[u8] = &[0xff, 0xd8, 0xff];
const RIFF_MAGIC: &[u8] = b"RIFF";
const WEBP_MAGIC: &[u8] = b"WEBP";
const WEBP_TAG_AT: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Png,
    Jpeg,
    Webp,
}

impl ImageKind {
    pub fn of(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(PNG_MAGIC) {
            Some(Self::Png)
        } else if bytes.starts_with(JPEG_MAGIC) {
            Some(Self::Jpeg)
        } else if bytes.starts_with(RIFF_MAGIC) && bytes.get(WEBP_TAG_AT..WEBP_TAG_AT + WEBP_MAGIC.len()) == Some(WEBP_MAGIC) {
            Some(Self::Webp)
        } else {
            None
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// The player's wallpaper: one copy next to the launcher's settings, so moving the source changes nothing.
pub struct WallpaperStore {
    folder: PathBuf,
}

fn too_big(what: &str) -> Failure {
    Failure::new(code::IMAGES_TOO_BIG, what)
}

fn unreadable(what: &str) -> Failure {
    Failure::new(code::WALLPAPER_UNREADABLE, what)
}

impl WallpaperStore {
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.to_path_buf() }
    }

    pub fn launcher() -> Option<Self> {
        Settings::file()?.parent().map(Self::new)
    }

    pub fn path(&self) -> PathBuf {
        self.folder.join(FILE_NAME)
    }

    pub fn exists(&self) -> bool {
        self.path().is_file()
    }

    /// Size and time of the copy: a new image gives a new stamp.
    pub fn stamp(&self) -> Option<String> {
        let meta = fs::metadata(self.path()).ok()?;
        let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis();
        Some(format!("{}-{modified}", meta.len()))
    }

    /// Copies an image read from `source` (named `what` in failures): PNG, JPEG or WebP, at most MAX_WALLPAPER_BYTES.
    pub fn store(&self, source: impl Read, what: &str) -> Result<ImageKind> {
        let mut bytes = Vec::new();
        source.take(MAX_WALLPAPER_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_WALLPAPER_BYTES {
            return Err(too_big(what));
        }
        let kind = ImageKind::of(&bytes).ok_or_else(|| unreadable(what))?;
        write_atomically(&self.path(), &bytes)?;
        Ok(kind)
    }

    pub fn data_url(&self) -> Result<String> {
        let path = self.path();
        let shown = path.display().to_string();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(Failure::new(code::MISSING_FILE, shown)),
            Err(e) => return Err(e.into()),
        };
        if bytes.len() as u64 > MAX_WALLPAPER_BYTES {
            return Err(too_big(&shown));
        }
        let kind = ImageKind::of(&bytes).ok_or_else(|| unreadable(&shown))?;
        Ok(format!("data:{};base64,{}", kind.mime(), base64::engine::general_purpose::STANDARD.encode(bytes)))
    }

    pub fn remove(&self) -> Result<()> {
        match fs::remove_file(self.path()) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}
