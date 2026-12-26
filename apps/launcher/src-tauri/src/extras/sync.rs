use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use minisign_verify::PublicKey;

use super::folders::{self, Place, Staged};
use super::{envelope, extras_folder, packs_folder, ContentKey, ContentManifest, Kind, Package, Record};
use super::{CONTENT_MANIFEST_ASSET, DOWNLOADS_FOLDER, STAGING_FOLDER};
use crate::blocking::blocking;
use crate::expansions::{self, PACK_FILE};
use crate::failure::{code, Failure, Result};
use crate::log_line;
use crate::releases::{Asset, Client, UpdateChannel};
use crate::safe_zip::ZipRules;
use crate::species::check_folder;
use crate::system_check;
use crate::verify;

const ANSWER_TIME: Duration = Duration::from_secs(30);
const SPACE_MARGIN: u64 = 200 * 1024 * 1024;
const MAX_UNPACKED_BYTES: u64 = 1024 * 1024 * 1024;
const RETIRED: &str = "retired";
const SHA_IN_NAME: usize = 12;

const RULES: ZipRules = ZipRules {
    max_zip_bytes: MAX_UNPACKED_BYTES,
    max_unpacked_bytes: MAX_UNPACKED_BYTES,
    max_files: 10_000,
    max_depth: 8,
    extensions: &["yaml", "webp", "png", "ktx2", "glb", "ogg"],
    too_big: code::EXPANSION_TOO_BIG,
    unsafe_path: code::EXPANSION_UNSAFE,
    not_zip: (code::EXPANSION_INVALID, "package:not-zip"),
};

pub struct Sync<'a> {
    pub client: &'a Client,
    pub channel: UpdateChannel,
    pub data: &'a Path,
    pub signing_key: &'a PublicKey,
    pub content_key: &'a ContentKey,
    pub game_version: &'a str,
    pub has_cards: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub installed: Vec<String>,
    /// Something is ready and waits for the game to end.
    pub waiting: bool,
}

/// What a checked package unpacked to.
enum Unpacked {
    Pack(PathBuf),
    Folders(Place, Vec<Staged>),
}

/// Reads the content manifest and installs what is new for this game. `enter` gives a guard that
/// keeps the game from starting while folders are swapped, or None when it must not be touched
/// now; what was downloaded stays for the next time. `progress` counts bytes over every package.
pub async fn sync<Guard>(asked: &Sync<'_>, enter: impl Fn() -> Option<Guard>, mut progress: impl FnMut(u64, u64)) -> Result<Outcome> {
    let (manifest, assets) = read_manifest(asked).await?;
    let mut record = Record::read(asked.data);
    if manifest.key != asked.content_key.id() {
        log_line!("own content: {} was made with another key", manifest.version);
        return Ok(Outcome::default());
    }
    if let Some(seen) = record.manifest.as_ref().filter(|seen| **seen > manifest.version) {
        log_line!("own content: {} is older than {seen}, seen before: refused", manifest.version);
        return Ok(Outcome::default());
    }
    if record.manifest.as_ref() != Some(&manifest.version) {
        record.manifest = Some(manifest.version.clone());
        record.write(asked.data)?;
    }
    let known = record.clone();
    let wanted: Vec<&Package> = manifest.packages.iter().filter(|package| wants(asked, &mut record, package)).collect();
    if record != known {
        record.write(asked.data)?;
    }
    forget_other_downloads(asked.data, &wanted);

    let total = wanted.iter().map(|package| package.size).sum();
    let (mut before, mut outcome) = (0, Outcome::default());
    for package in wanted {
        let got = async {
            let file = fetch(asked, package, &assets, |done| progress(before + done, total)).await?;
            install(asked, package, file, &enter, &mut record).await
        };
        match got.await {
            Ok(true) => {
                log_line!("own content: {} {} is installed", package.id, package.version);
                outcome.installed.push(package.id.clone());
            }
            Ok(false) => {
                log_line!("own content: {} {} waits for the game to end", package.id, package.version);
                outcome.waiting = true;
            }
            Err(failure) => {
                log_line!("own content: {} {} was not installed: {failure}", package.id, package.version);
                if !may_pass(&failure) {
                    let _ = fs::remove_file(download_path(asked.data, package));
                    record.refuse(package);
                    record.write(asked.data)?;
                }
            }
        }
        before += package.size;
    }
    Ok(outcome)
}

/// A failure of the network or the disk: the same package may work the next time.
fn may_pass(failure: &Failure) -> bool {
    [code::NETWORK, code::AUTH, code::IO, code::NO_SPACE].contains(&failure.code)
}

fn wants(asked: &Sync<'_>, record: &mut Record, package: &Package) -> bool {
    let in_place = package.kind != Kind::Pack || packs_folder(asked.data).join(&package.id).join(PACK_FILE).is_file();
    package.suits(asked.game_version, asked.has_cards)
        && !(record.has(package) && in_place)
        && !record.gave_up(package)
        && !folders::all_decided(asked.data, &package.packs, record)
}

async fn read_manifest(asked: &Sync<'_>) -> Result<(ContentManifest, Vec<Asset>)> {
    let reading = async {
        let assets = asked.client.newest_with(CONTENT_MANIFEST_ASSET, asked.channel).await?;
        let asset = assets.iter().find(|asset| asset.name == CONTENT_MANIFEST_ASSET);
        let text = asked.client.fetch_text(asset.ok_or_else(|| Failure::new(code::NO_RELEASE, ""))?).await?;
        Ok((ContentManifest::parse(&text, asked.signing_key)?, assets))
    };
    tokio::time::timeout(ANSWER_TIME, reading).await.unwrap_or_else(|_| Err(Failure::new(code::NETWORK, "no answer in time")))
}

fn downloads(data: &Path) -> PathBuf {
    extras_folder(data).join(DOWNLOADS_FOLDER)
}

fn download_path(data: &Path, package: &Package) -> PathBuf {
    let sha: String = package.sha256.chars().filter(char::is_ascii_alphanumeric).take(SHA_IN_NAME).collect();
    downloads(data).join(format!("{}-{sha}.enc", package.id))
}

fn forget_other_downloads(data: &Path, wanted: &[&Package]) {
    let kept: Vec<_> = wanted.iter().map(|package| download_path(data, package).with_extension("")).collect();
    for entry in fs::read_dir(downloads(data)).into_iter().flatten().flatten() {
        if !kept.contains(&entry.path().with_extension("")) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The package's file, whole and checked: size, SHA-256 and signature.
async fn fetch(asked: &Sync<'_>, package: &Package, assets: &[Asset], mut progress: impl FnMut(u64)) -> Result<PathBuf> {
    let file = download_path(asked.data, package);
    let here = [file.clone(), file.with_extension("part")].iter().filter_map(|part| fs::metadata(part).ok()).map(|part| part.len()).max().unwrap_or(0);
    let needed = package.size.saturating_sub(here) + package.size + package.unpacked + SPACE_MARGIN;
    let free = system_check::free_bytes(asked.data);
    if !system_check::enough(free, needed) {
        return Err(Failure::new(code::NO_SPACE, format!("{free:?} free, {needed} needed")));
    }
    if !file.is_file() {
        let asset = assets.iter().find(|asset| asset.name == package.file).ok_or_else(|| Failure::new(code::NETWORK, format!("no {} in the release", package.file)))?;
        log_line!("own content: downloading {} {} ({} bytes)", package.id, package.version, package.size);
        asked.client.download_resuming(asset, &file, package.size, &mut progress).await?;
    }
    progress(package.size);
    let (path, sha256, signature, key) = (file.clone(), package.sha256.clone(), package.signature.clone(), asked.signing_key.clone());
    blocking(move || {
        verify::check_sha256(&path, &sha256)?;
        verify::check_signature(&path, &signature, &key)
    })
    .await?;
    Ok(file)
}

/// Decrypts, unpacks and checks the package beside its place, then swaps it in; false when `enter`
/// says it cannot be now.
async fn install<Guard>(asked: &Sync<'_>, package: &Package, file: PathBuf, enter: &impl Fn() -> Option<Guard>, record: &mut Record) -> Result<bool> {
    if enter().is_none() {
        return Ok(false);
    }
    let staging = extras_folder(asked.data).join(STAGING_FOLDER);
    let (data, sealed, folder, wanted, key) = (asked.data.to_path_buf(), file.clone(), staging.clone(), package.clone(), asked.content_key.clone());
    let unpacked = blocking(move || stage(&data, &sealed, &folder, &wanted, &key)).await;
    let outcome = unpacked.and_then(|unpacked| {
        let Some(_guard) = enter() else { return Ok(false) };
        let retired = staging.join(RETIRED);
        match unpacked {
            Unpacked::Pack(root) => folders::swap(&root, &packs_folder(asked.data).join(&package.id), &retired)?,
            Unpacked::Folders(place, all) => folders::install(asked.data, place, &all, &retired, record)?,
        }
        record.installed(package);
        record.write(asked.data)?;
        Ok(true)
    });
    let _ = fs::remove_dir_all(&staging);
    if matches!(outcome, Ok(true)) {
        let _ = fs::remove_file(&file);
    }
    outcome
}

fn stage(data: &Path, sealed: &Path, staging: &Path, package: &Package, key: &ContentKey) -> Result<Unpacked> {
    let _ = fs::remove_dir_all(staging);
    fs::create_dir_all(staging)?;
    let zip = staging.join("package.zip");
    let mut plain = File::create(&zip)?;
    envelope::open(File::open(sealed)?, &mut plain, &package.id, key)?;
    plain.flush()?;
    drop(plain);
    let root = staging.join(&package.id);
    let rules = if package.kind == Kind::Expansion { &expansions::RULES } else { &RULES };
    let names = rules.unzip(&zip, &root)?;
    fs::remove_file(&zip)?;
    let folders = |place: Place, found: Vec<(PathBuf, String)>| {
        let staged: Result<Vec<Staged>> = found.into_iter().map(|(root, id)| Staged::read(data, place, id, root)).collect();
        staged.map(|staged| Unpacked::Folders(place, staged))
    };
    match package.kind {
        Kind::Pack if root.join(PACK_FILE).is_file() => Ok(Unpacked::Pack(root)),
        Kind::Species => folders(Place::Species, species_in(&root)?),
        Kind::Expansion => folders(Place::Expansions, expansions::check_packs(&root, &names, &package.packs)?),
        _ => Err(Failure::new(code::EXPANSION_INVALID, format!("{}: nothing to install", package.id))),
    }
}

/// One folder per species, each checked like a species package of the player.
fn species_in(root: &Path) -> Result<Vec<(PathBuf, String)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root)? {
        let folder = entry?.path();
        let id = check_folder(&folder)?;
        if folder.file_name().and_then(|name| name.to_str()) != Some(&id) {
            return Err(Failure::new(code::SPECIES_INVALID, "folder:not-the-id"));
        }
        found.push((folder, id));
    }
    found.sort();
    Ok(found)
}
