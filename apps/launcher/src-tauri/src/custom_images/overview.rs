use super::*;

impl CustomImages {
    /// Copies the originals into a new folder inside `destination`, with a guide in `language`.
    pub fn export(&self, catalogue: &Catalogue, destination: &Path, language: &str) -> Result<PathBuf> {
        let folder = (1..)
            .map(|n| if n == 1 { destination.join(EXPORT_FOLDER) } else { destination.join(format!("{EXPORT_FOLDER}-{n}")) })
            .find(|folder| !folder.exists())
            .unwrap_or_else(|| destination.join(EXPORT_FOLDER));
        for target in catalogue.images.keys() {
            let to = folder.join(target);
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(self.originals().join(target), to)?;
        }
        fs::copy(self.originals().join(MAPS_FILE), folder.join(MAPS_FILE))?;
        fs::write(folder.join(README_FILE), readme(language))?;
        Ok(folder)
    }

    /// An image as a data: URL, the original or the player's.
    pub fn thumbnail(&self, catalogue: &Catalogue, target: &str, custom: bool) -> Result<String> {
        if catalogue.size_of(target).is_none() {
            return Err(Failure::new(code::IMAGES_UNKNOWN, target));
        }
        let folder = if custom { self.pack() } else { self.originals() };
        let bytes = fs::read(folder.join(target))?;
        Ok(format!("{PNG_DATA_URL}{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
    }

    pub fn overview(&self, catalogue: &Catalogue, prepared: bool) -> Overview {
        let custom = self.custom_targets();
        let row = |target: &str, variant: String| {
            let size = catalogue.images[target];
            let is_custom = custom.contains(target);
            FileRow {
                target: target.to_string(),
                variant,
                width: size.width,
                height: size.height,
                custom: is_custom,
                custom_scale: if is_custom { self.custom_scale(catalogue, target) } else { None },
            }
        };
        let mut maps: BTreeMap<String, Vec<FileRow>> = BTreeMap::new();
        let mut images: BTreeMap<String, Vec<FileRow>> = BTreeMap::new();
        for target in catalogue.images.keys() {
            let stem = &target[..target.len() - PNG_EXTENSION.len()];
            if let Some(map) = map_of(target) {
                let variant = stem.rsplit('/').next().unwrap_or_default();
                let variant = variant.strip_prefix(BACKGROUND_PREFIX).unwrap_or(variant).to_string();
                maps.entry(map.to_string()).or_default().push(row(target, variant));
            } else if let Some((image, palette)) = stem.rsplit_once(PALETTE_SUFFIX) {
                images.entry(image.to_string()).or_default().push(row(target, palette.to_string()));
            }
        }
        let mut groups: BTreeMap<(u8, String), Group> = BTreeMap::new();
        for (map, mut files) in maps {
            files.sort_by_key(|file| variant_rank(&file.variant));
            let key = map_prefix(&map);
            let name = catalogue.names.get(&map).cloned().unwrap_or_default();
            groups
                .entry((0, key.clone()))
                .or_insert_with(|| Group { key, kind: "maps", name: String::new(), entries: Vec::new() })
                .entries
                .push(Entry { id: map, name, files });
        }
        for (image, mut files) in images {
            files.sort_by_key(|file| file.variant.parse::<u32>().unwrap_or(u32::MAX));
            let key = image.rsplit_once('/').map_or(image.as_str(), |(folder, _)| folder).to_string();
            groups
                .entry((1, key.clone()))
                .or_insert_with(|| Group { key, kind: "images", name: String::new(), entries: Vec::new() })
                .entries
                .push(Entry { id: image, name: String::new(), files });
        }
        let mut groups: Vec<Group> = groups.into_values().collect();
        for group in groups.iter_mut().filter(|group| group.kind == "maps") {
            group.name = most_common(group.entries.iter().map(|entry| entry.name.as_str()));
        }
        Overview { prepared, enabled: self.enabled(), custom_count: custom.len(), groups }
    }
}

fn variant_rank(variant: &str) -> (usize, String) {
    let rank = VARIANT_ORDER.iter().position(|known| *known == variant).unwrap_or(VARIANT_ORDER.len());
    (rank, variant.to_string())
}

/// The letters a map id starts with (mayo01 → mayo), or the whole id when it starts otherwise.
fn map_prefix(map: &str) -> String {
    let letters: String = map.chars().take_while(char::is_ascii_lowercase).collect();
    if letters.is_empty() { map.to_string() } else { letters }
}

/// The name most maps share; on a tie, the first map's.
fn most_common<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for name in names.filter(|name| !name.is_empty()) {
        match counts.iter_mut().find(|(known, _)| *known == name) {
            Some((_, count)) => *count += 1,
            None => counts.push((name, 1)),
        }
    }
    let most = counts.iter().map(|(_, count)| *count).max().unwrap_or_default();
    counts.into_iter().find(|(_, count)| *count == most).map(|(name, _)| name.to_string()).unwrap_or_default()
}

