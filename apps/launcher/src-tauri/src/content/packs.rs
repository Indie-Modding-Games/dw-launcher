use super::*;

pub(super) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// The other form of a pack in a content folder: the archive of a folder, the folder of an archive.
pub(super) fn other_form(pack: &Path) -> PathBuf {
    if pack.extension().is_some_and(|e| e == PACK_EXTENSION) {
        pack.with_extension("")
    } else {
        with_suffix(pack, &format!(".{PACK_EXTENSION}"))
    }
}

/// Moves a pack out of content/ into a work folder in one step, then removes it: the game never
/// sees half of it.
pub(super) fn retire(pack: &Path, work: &Path) -> Result<()> {
    if !pack.exists() {
        return Ok(());
    }
    let name = pack.file_name().unwrap_or_default().to_string_lossy();
    let retired = work.join(format!("{name}{RETIRED_SUFFIX}"));
    let _ = fs::remove_dir_all(&retired);
    let _ = fs::remove_file(&retired);
    fs::rename(pack, &retired).map_err(|e| Failure::new(code::EXTRACT_FAILED, format!("{}: {e}", pack.display())))?;
    if retired.is_dir() {
        let _ = fs::remove_dir_all(&retired);
    } else {
        let _ = fs::remove_file(&retired);
    }
    Ok(())
}

/// Moves each pack of the partial folder (an archive, or a folder with its manifest and a name
/// without a dot: never dwx's work beside them) into content/. It replaces the installed pack of the
/// same name, which goes only once the new one is in place, and then the other form of it (the base
/// folder of an older install, when base.pak comes): until then the game mounts the old one whole.
pub(super) fn install_packs(partial: &Path, content: &Path) -> Result<()> {
    fs::create_dir_all(content)?;
    let mut packs = Vec::new();
    for entry in fs::read_dir(partial)?.flatten() {
        let path = entry.path();
        let archive = path.extension().is_some_and(|e| e == PACK_EXTENSION) && path.is_file();
        let folder = path.extension().is_none() && path.join("pack.yaml").is_file();
        if archive || folder {
            packs.push(path);
        }
    }
    for pack in packs {
        let target = content.join(pack.file_name().unwrap_or_default());
        if target.is_dir() {
            retire(&target, partial)?;
        }
        fs::rename(&pack, &target).map_err(|e| Failure::new(code::EXTRACT_FAILED, format!("{}: {e}", target.display())))?;
        retire(&other_form(&target), partial)?;
    }
    Ok(())
}

