use super::*;

impl CustomImages {

    /// The scale of an image in the pack, as the game would take it.
    pub(super) fn custom_scale(&self, catalogue: &Catalogue, target: &str) -> Option<u32> {
        let mut pack = Picked::Folder(self.pack());
        let size = png::size(&pack.header(target).ok()?)?;
        png::whole_scale(catalogue.size_of(target)?, size)
    }

    /// The scale every other background of the map has in the pack, leaving out `except`.
    pub(super) fn map_scale(&self, catalogue: &Catalogue, map: &str, except: &BTreeSet<String>) -> Option<u32> {
        self.custom_targets()
            .iter()
            .filter(|target| map_of(target) == Some(map) && !except.contains(*target))
            .find_map(|target| self.custom_scale(catalogue, target))
    }

    /// Checks one file for an image: a PNG, the original's aspect ratio, 1 to MAX_SCALE times its
    /// size, not the original itself. `bytes` may be only the header unless the size is the same.
    pub(super) fn check(&self, catalogue: &Catalogue, target: &str, header: &[u8]) -> Checked {
        let original = catalogue.size_of(target).ok_or(Problem::UnknownName)?;
        let size = png::size(header).ok_or(Problem::NotPng)?;
        let scale = png::whole_scale(original, size).ok_or(Problem::WrongSize {
            width: size.width,
            height: size.height,
            expected_width: original.width,
            expected_height: original.height,
        })?;
        if scale > png::MAX_SCALE {
            return Err(Problem::TooLarge { scale });
        }
        Ok(scale)
    }

    pub(super) fn same_as_original(&self, target: &str, bytes: &[u8]) -> bool {
        fs::read(self.originals().join(target)).is_ok_and(|original| original == bytes)
    }

    /// What a folder or .zip would change: the files matched to images and checked, those
    /// refused and why, those equal to the originals.
    pub fn inspect(&self, catalogue: &Catalogue, picked: &mut Picked) -> Result<BulkSummary> {
        let mut summary = BulkSummary::default();
        let mut taken = BTreeSet::new();
        for name in picked.names()? {
            if !name.to_lowercase().ends_with(PNG_EXTENSION) {
                summary.ignored += 1;
                continue;
            }
            let Some(target) = catalogue.target_of(&name) else {
                summary.rejected.push(Rejected { name, problem: Problem::UnknownName });
                continue;
            };
            if !taken.insert(target.clone()) {
                summary.rejected.push(Rejected { name, problem: Problem::Duplicate });
                continue;
            }
            match self.check(catalogue, &target, &picked.header(&name)?) {
                Ok(1) if self.same_as_original(&target, &picked.read(&name)?) => summary.unchanged += 1,
                Ok(scale) => summary.matched.push(Matched { name, target, scale }),
                Err(problem) => summary.rejected.push(Rejected { name, problem }),
            }
        }
        self.refuse_mixed_scales(catalogue, &mut summary);
        Ok(summary)
    }

    /// A map whose backgrounds would end with two scales keeps none of the new ones.
    pub(super) fn refuse_mixed_scales(&self, catalogue: &Catalogue, summary: &mut BulkSummary) {
        let replaced: BTreeSet<String> = summary.matched.iter().map(|m| m.target.clone()).collect();
        let mut scales: BTreeMap<String, u32> = BTreeMap::new();
        let mut mixed: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        for matched in &summary.matched {
            let Some(map) = map_of(&matched.target) else { continue };
            let first = *scales
                .entry(map.to_string())
                .or_insert_with(|| self.map_scale(catalogue, map, &replaced).unwrap_or(matched.scale));
            if first != matched.scale {
                mixed.insert(map.to_string(), (first, matched.scale));
            }
        }
        let (kept, refused): (Vec<_>, Vec<_>) = std::mem::take(&mut summary.matched)
            .into_iter()
            .partition(|m| map_of(&m.target).is_none_or(|map| !mixed.contains_key(map)));
        summary.matched = kept;
        for matched in refused {
            let (scale, other) = mixed[map_of(&matched.target).unwrap_or_default()];
            let problem = Problem::MixedScale { scale: matched.scale, other: if matched.scale == scale { other } else { scale } };
            summary.rejected.push(Rejected { name: matched.name, problem });
        }
    }

    /// Inspects a folder or .zip and copies the files it matched into the pack.
    pub fn apply(&self, catalogue: &Catalogue, picked: &mut Picked) -> Result<BulkSummary> {
        let mut summary = self.inspect(catalogue, picked)?;
        for matched in &summary.matched {
            let bytes = picked.read(&matched.name)?;
            self.store(&matched.target, &bytes)?;
        }
        summary.applied = true;
        Ok(summary)
    }

    /// Sets one image from one file, checked as a bulk load checks it.
    pub fn assign(&self, catalogue: &Catalogue, target: &str, file: &Path) -> Result<Checked> {
        if catalogue.size_of(target).is_none() {
            return Ok(Err(Problem::UnknownName));
        }
        let size = fs::metadata(file)?.len();
        if size > picked::MAX_FILE_BYTES {
            return Err(Failure::new(code::IMAGES_TOO_BIG, file.display().to_string()));
        }
        let bytes = fs::read(file)?;
        let scale = match self.check(catalogue, target, &bytes) {
            Ok(1) if self.same_as_original(target, &bytes) => return Ok(Err(Problem::Unchanged)),
            Ok(scale) => scale,
            Err(problem) => return Ok(Err(problem)),
        };
        if let Some(map) = map_of(target) {
            let except = BTreeSet::from([target.to_string()]);
            if let Some(other) = self.map_scale(catalogue, map, &except).filter(|other| *other != scale) {
                return Ok(Err(Problem::MixedScale { scale, other }));
            }
        }
        self.store(target, &bytes)?;
        Ok(Ok(scale))
    }

    /// Puts an image back to the original: its file leaves the pack.
    pub fn reset(&self, catalogue: &Catalogue, target: &str) -> Result<()> {
        if catalogue.size_of(target).is_none() {
            return Err(Failure::new(code::IMAGES_UNKNOWN, target));
        }
        let file = self.pack().join(target);
        if file.is_file() {
            fs::remove_file(file)?;
        }
        Ok(())
    }

}
