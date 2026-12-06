use super::*;

/// The images of the game the player can replace, by their path in the pack, and the map names.
pub struct Catalogue {
    pub(super) images: BTreeMap<String, Size>,
    pub(super) names: BTreeMap<String, String>,
}

impl Catalogue {
    /// No images: the originals are not exported yet.
    pub fn empty() -> Self {
        Self { images: BTreeMap::new(), names: BTreeMap::new() }
    }

    /// Reads an export: every PNG's size from its header, and the map names.
    pub fn load(originals: &Path) -> Result<Self> {
        let mut files = Picked::Folder(originals.to_path_buf());
        let mut images = BTreeMap::new();
        for name in files.names()? {
            if !name.ends_with(PNG_EXTENSION) {
                continue;
            }
            if let Some(size) = png::size(&files.header(&name)?) {
                images.insert(name, size);
            }
        }
        let names = fs::read_to_string(originals.join(MAPS_FILE))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(id, name)| (id.to_string(), name.trim().to_string()))
            .collect();
        Ok(Self { images, names })
    }

    pub fn size_of(&self, target: &str) -> Option<Size> {
        self.images.get(target).copied()
    }

    /// The image a file names: its path from the first map/ or texture/ folder on, in lowercase,
    /// so a folder or .zip that holds the export inside another folder still matches.
    pub fn target_of(&self, name: &str) -> Option<String> {
        let lower = name.replace('\\', "/").to_lowercase();
        let parts: Vec<&str> = lower.split('/').filter(|part| !part.is_empty()).collect();
        let start = parts.iter().position(|part| *part == MAP_ROOT || *part == TEXTURE_ROOT)?;
        let target = parts[start..].join("/");
        self.images.contains_key(&target).then_some(target)
    }
}

/// The map a background belongs to (map/<map>/...), or nothing for an image of texture/.
pub(super) fn map_of(target: &str) -> Option<&str> {
    let rest = target.strip_prefix(MAP_ROOT)?.strip_prefix('/')?;
    rest.split_once('/').map(|(map, _)| map)
}

