use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::chunked_io;
use crate::failure::{code, Failure, Result};

const STAGING_FOLDER: &str = ".staging";

/// What a package the player picks may hold, and the failure codes its refusals carry.
pub struct ZipRules {
    pub max_zip_bytes: u64,
    pub max_unpacked_bytes: u64,
    pub max_files: usize,
    pub max_depth: usize,
    /// The file extensions a package may hold (lowercase, without the dot); empty: any.
    pub extensions: &'static [&'static str],
    pub too_big: &'static str,
    pub unsafe_path: &'static str,
    /// The failure for a file that is no zip, as (code, detail).
    pub not_zip: (&'static str, &'static str),
}

impl ZipRules {
    pub fn too_big(&self, what: &str) -> Failure {
        Failure::new(self.too_big, what.to_string())
    }

    pub fn unsafe_path(&self, name: &str) -> Failure {
        Failure::new(self.unsafe_path, name.to_string())
    }

    fn allows(&self, relative: &Path) -> bool {
        self.extensions.is_empty() || relative.extension().and_then(|e| e.to_str()).is_some_and(|e| self.extensions.contains(&e.to_ascii_lowercase().as_str()))
    }

    /// Copies `reader` to `destination`, taking what it writes from `budget`.
    pub fn copy_limited(&self, reader: &mut impl Read, destination: &Path, budget: &mut u64) -> Result<()> {
        chunked_io::copy_limited(reader, destination, budget, || self.too_big("unpacked"))
    }

    /// Unpacks `archive` into `target`, refusing paths that leave it, links, backslashes, files of
    /// other types and anything over the limits. Gives every entry's path as the zip names it, `/`
    /// between folders and after a folder's own entry: on a disk that ignores case, two of them may
    /// have become one file.
    pub fn unzip(&self, archive: &Path, target: &Path) -> Result<Vec<String>> {
        if fs::metadata(archive)?.len() > self.max_zip_bytes {
            return Err(self.too_big("zip"));
        }
        let bad = |_: zip::result::ZipError| Failure::new(self.not_zip.0, self.not_zip.1);
        let mut zip = zip::ZipArchive::new(File::open(archive)?).map_err(bad)?;
        if zip.len() > self.max_files {
            return Err(self.too_big("files"));
        }
        let mut budget = self.max_unpacked_bytes;
        let mut names = Vec::with_capacity(zip.len());
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(bad)?;
            let name = entry.name().to_string();
            let Some(relative) = entry.enclosed_name() else {
                return Err(self.unsafe_path(&name));
            };
            if name.contains('\\') || relative.components().count() > self.max_depth || entry.is_symlink() {
                return Err(self.unsafe_path(&name));
            }
            let listed = relative.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
            if entry.is_dir() {
                fs::create_dir_all(target.join(relative))?;
                names.push(format!("{listed}/"));
                continue;
            }
            if !self.allows(&relative) {
                return Err(self.unsafe_path(&name));
            }
            // The size the archive claims is checked before reading, the real one while reading.
            if entry.size() > budget {
                return Err(self.too_big("unpacked"));
            }
            self.copy_limited(&mut entry, &target.join(relative), &mut budget)?;
            names.push(listed);
        }
        Ok(names)
    }
}

impl ZipRules {
    /// Unpacks the .zip `package` into `staging` and gives the folder that holds `marker`
    /// (package_root); no marker is the failure "<marker>:missing".
    pub fn unpack(&self, package: &Path, staging: &Path, marker: &str) -> Result<PathBuf> {
        self.unpack_listed(package, staging, marker).map(|(root, _)| root)
    }

    /// As unpack, with the zip's entries under that folder, relative to it (ZipRules::unzip).
    pub fn unpack_listed(&self, package: &Path, staging: &Path, marker: &str) -> Result<(PathBuf, Vec<String>)> {
        if !package.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
            return Err(Failure::new(self.not_zip.0, self.not_zip.1));
        }
        if !package.is_file() {
            return Err(Failure::new(code::MISSING_FILE, package.display().to_string()));
        }
        fs::create_dir_all(staging)?;
        let names = self.unzip(package, staging)?;
        let root = package_root(staging, marker)?.ok_or_else(|| Failure::new(self.not_zip.0, format!("{marker}:missing")))?;
        let prefix = root.strip_prefix(staging).ok().and_then(|folder| folder.to_str()).filter(|folder| !folder.is_empty()).map(|folder| format!("{folder}/"));
        let names = match prefix {
            Some(prefix) => names.iter().filter_map(|name| name.strip_prefix(&prefix)).filter(|name| !name.is_empty()).map(str::to_string).collect(),
            None => names,
        };
        Ok((root, names))
    }
}

/// Whether an unpacked package's folder is named `id`: always for files at the zip's root.
pub fn named_as(root: &Path, staging: &Path, id: &str) -> bool {
    root == staging || root.file_name().and_then(|name| name.to_str()) == Some(id)
}

/// The folder in `unpacked` that holds `marker`: itself, or its only subfolder (a zip of a folder).
pub fn package_root(unpacked: &Path, marker: &str) -> Result<Option<PathBuf>> {
    if unpacked.join(marker).is_file() {
        return Ok(Some(unpacked.to_path_buf()));
    }
    let entries: Vec<_> = fs::read_dir(unpacked)?.flatten().collect();
    if let [only] = entries.as_slice() {
        if only.file_type()?.is_dir() && only.path().join(marker).is_file() {
            return Ok(Some(only.path()));
        }
    }
    Ok(None)
}

/// Unpacks and checks a package in `<folder>/.staging` with `stage`, which gives the unpacked folder
/// and its id, then moves that folder to `<folder>/<id>`, replacing an installed one.
pub fn install_staged(folder: &Path, stage: impl FnOnce(&Path) -> Result<(PathBuf, String)>) -> Result<String> {
    let staging = folder.join(STAGING_FOLDER);
    let _ = fs::remove_dir_all(&staging);
    let installed = stage(&staging).and_then(|(root, id)| {
        let target = folder.join(&id);
        if target.exists() {
            fs::remove_dir_all(&target)?;
        }
        fs::rename(&root, &target)?;
        Ok(id)
    });
    let _ = fs::remove_dir_all(&staging);
    installed
}
