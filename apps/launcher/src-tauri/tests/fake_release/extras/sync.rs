use std::io::{Cursor, Write};

use dwe_launcher::extras::{self, Outcome, Sync, CONTENT_MANIFEST_ASSET, CONTENT_REPOSITORY};
use dwe_launcher::species::SpeciesStore;

use super::super::*;
use super::seal::{content_key, seal};

const CONTENT_KEY: [u8; 32] = [7; 32];
const OTHER_KEY: [u8; 32] = [8; 32];
pub const GAME: &str = "0.9.0-preview.10";
const GITHUB_TOKEN: &str = "placeholder-github-token";
const PEBBLE: &str = "own.pebble";
const STONE: &str = "own.stone";

pub type Files = Vec<(String, Vec<u8>)>;

/// One package of a release, before it is sealed.
pub struct Package {
    pub id: &'static str,
    pub kind: &'static str,
    pub files: Files,
    pub min_game: &'static str,
    pub needs: &'static [&'static str],
    pub packs: &'static [&'static str],
}

/// Bytes that no compression makes smaller.
pub fn noise(seed: u8, size: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_u32 ^ u32::from(seed);
    std::iter::repeat_with(|| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as u8
    })
    .take(size)
    .collect()
}

fn art(seed: u8) -> Package {
    let files = vec![("pack.yaml".into(), b"id: own_art\n".to_vec()), ("duel/art/full/one.webp".into(), noise(seed, 3_000_000))];
    Package { id: "art", kind: "pack", files, min_game: "0.9.0-preview.10", needs: &[], packs: &[] }
}

pub fn species_files(id: &str, version: &str) -> Files {
    fn read(folder: &Path, prefix: &str, out: &mut Files) {
        for entry in fs::read_dir(folder).unwrap().flatten() {
            let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                read(&entry.path(), &name, out);
            } else {
                out.push((name, fs::read(entry.path()).unwrap()));
            }
        }
    }
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../engine/packages/content/examples/species/sample.pebblemon");
    let mut files = Vec::new();
    read(&sample, id, &mut files);
    let definition = files.iter_mut().find(|(name, _)| name.ends_with("/species.yaml")).unwrap();
    let text = String::from_utf8(definition.1.clone()).unwrap().replace("sample.pebblemon", id);
    definition.1 = format!("{text}# {version}\n").into_bytes();
    files
}

fn own_species(version: &str) -> Package {
    let files = [species_files(PEBBLE, version), species_files(STONE, version)].concat();
    Package { id: "species", kind: "species", files, min_game: "0.9.0-preview.10", needs: &[], packs: &[] }
}

fn zip_of(files: &Files) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// The content repository's releases on a fake GitHub, and a player's data folder.
pub struct World {
    dir: tempfile::TempDir,
    pub data: PathBuf,
    signer: Signer,
    port: u16,
    server: Option<Child>,
}

impl World {
    /// None where python3 is missing; the launcher image has it.
    pub fn new() -> Option<Self> {
        if !has("python3") {
            eprintln!("skipped: python3 is needed to run the fake GitHub");
            return None;
        }
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("game")).unwrap();
        fs::create_dir_all(dir.path().join("content")).unwrap();
        let data = dir.path().join("data");
        let mut world = Self { dir, data, signer: Signer::new(), port: free_port(), server: None };
        world.go_online();
        Some(world)
    }

    fn content(&self) -> PathBuf {
        self.dir.path().join("content")
    }

    fn github(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn go_online(&mut self) {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("tools/fake_release_server.py");
        let program = std::process::Command::new("python3")
            .arg(tool)
            .arg(self.dir.path().join("game"))
            .arg("--content-root")
            .arg(self.content())
            .args(["--port", &self.port.to_string(), "--token", GITHUB_TOKEN, "--repo", REPO])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        self.server = Some(Child(program.unwrap()));
        wait_for(self.port);
    }

    pub fn publish(&self, version: &str, packages: &[Package]) {
        self.publish_with(version, packages, &CONTENT_KEY);
    }

    fn publish_with(&self, version: &str, packages: &[Package], sealed_with: &[u8; 32]) {
        let folder = self.content().join(format!("v{version}"));
        fs::create_dir_all(&folder).unwrap();
        let listed: Vec<_> = packages
            .iter()
            .map(|package| {
                let sealed = seal(&zip_of(&package.files), package.id, sealed_with);
                let file = format!("{}-{version}.enc", package.id);
                fs::write(folder.join(&file), &sealed).unwrap();
                serde_json::json!({ "id": package.id, "kind": package.kind, "version": version, "file": file, "size": sealed.len(),
                    "sha256": sha256(&sealed), "signature": self.signer.sign(&sealed), "unpacked": 4_000_000,
                    "min_game": package.min_game, "needs": package.needs, "packs": package.packs })
            })
            .collect();
        let payload = serde_json::json!({ "format": 1, "version": version, "key": content_key(&CONTENT_KEY).id(), "packages": listed }).to_string();
        let signature = self.signer.sign(payload.as_bytes());
        let payload = base64::engine::general_purpose::STANDARD.encode(payload);
        fs::write(folder.join(CONTENT_MANIFEST_ASSET), serde_json::json!({ "payload": payload, "signature": signature }).to_string()).unwrap();
    }

    pub async fn sync(&self) -> dwe_launcher::failure::Result<Outcome> {
        self.sync_as(GAME, false).await.0
    }

    /// One check with this game; also every count of bytes it told.
    pub async fn sync_as(&self, game_version: &str, has_cards: bool) -> (dwe_launcher::failure::Result<Outcome>, Vec<(u64, u64)>) {
        let client = Client::new(&self.github(), CONTENT_REPOSITORY, Some(GITHUB_TOKEN.into())).unwrap();
        self.sync_through(&client, &content_key(&CONTENT_KEY), game_version, has_cards, true).await
    }

    async fn sync_through(
        &self,
        client: &Client,
        content_key: &extras::ContentKey,
        game_version: &str,
        has_cards: bool,
        may_enter: bool,
    ) -> (dwe_launcher::failure::Result<Outcome>, Vec<(u64, u64)>) {
        let signing_key = verify::public_key(&self.signer.public()).unwrap();
        let asked = Sync { client, channel: STABLE, data: &self.data, signing_key: &signing_key, content_key, game_version, has_cards };
        let mut told = Vec::new();
        let outcome = extras::sync(&asked, || may_enter.then_some(()), |done, total| told.push((done, total))).await;
        (outcome, told)
    }

    fn picture(&self) -> Option<Vec<u8>> {
        fs::read(self.data.join("extras/packs/art/duel/art/full/one.webp")).ok()
    }

    fn species(&self, id: &str) -> Option<String> {
        fs::read_to_string(self.data.join("species").join(id).join("species.yaml")).ok()
    }

    fn species_is_on(&self, id: &str) -> bool {
        SpeciesStore::new(&self.data).list("en").iter().any(|species| species.id == id && species.enabled)
    }

    /// No download, no decrypted file and no half install is left behind.
    pub fn assert_clean(&self) {
        let downloads = fs::read_dir(self.data.join("extras/downloads")).map(|found| found.count()).unwrap_or(0);
        assert_eq!(downloads, 0, "a download is left");
        assert!(!self.data.join("extras/staging").exists());
    }

    fn cut_after(&self, bytes: u64) {
        fs::write(self.content().join("cut-after"), bytes.to_string()).unwrap();
    }

    fn change_a_byte(&self, version: &str, file: &str) {
        let path = self.content().join(format!("v{version}")).join(file);
        let mut sealed = fs::read(&path).unwrap();
        let middle = sealed.len() / 2;
        sealed[middle] ^= 1;
        fs::write(path, sealed).unwrap();
    }
}

pub fn installed(ids: &[&str]) -> Outcome {
    Outcome { installed: ids.iter().map(|id| id.to_string()).collect(), waiting: false }
}

#[tokio::test]
async fn a_new_install_then_an_update() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1), own_species("one")]);
    assert_eq!(world.sync().await.unwrap(), installed(&["art", "species"]));
    assert_eq!(world.picture().unwrap(), noise(1, 3_000_000));
    assert!(world.species_is_on(PEBBLE) && world.species_is_on(STONE));
    assert_eq!(extras::mounted(&world.data, Some(GAME)), [world.data.join("extras/packs/art")]);
    world.assert_clean();

    let (again, told) = world.sync_as(GAME, false).await;
    assert_eq!((again.unwrap(), told), (Outcome::default(), vec![]), "nothing new, nothing downloaded");

    world.publish("1.1.0", &[art(2), own_species("one")]);
    world.publish("1.2.0", &[art(2), own_species("two")]);
    assert_eq!(world.sync().await.unwrap(), installed(&["art", "species"]));
    assert_eq!(world.picture().unwrap(), noise(2, 3_000_000));
    assert!(world.species(PEBBLE).unwrap().ends_with("# two\n"));
    world.assert_clean();
}

#[tokio::test]
async fn offline_nothing_changes_and_the_next_check_goes_on() {
    let Some(mut world) = World::new() else { return };
    world.publish("1.0.0", &[art(1)]);
    world.sync().await.unwrap();
    world.publish("1.1.0", &[art(2)]);
    world.server = None;
    assert_eq!(world.sync().await.unwrap_err().code, code::NETWORK);
    assert_eq!(world.picture().unwrap(), noise(1, 3_000_000));
    world.go_online();
    assert_eq!(world.sync().await.unwrap(), installed(&["art"]));
    assert_eq!(world.picture().unwrap(), noise(2, 3_000_000));
}

#[tokio::test]
async fn a_cut_download_goes_on_where_it_stopped() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1)]);
    // The manifest is small and comes first: the cut is for the package.
    let client = Client::new(&world.github(), CONTENT_REPOSITORY, Some(GITHUB_TOKEN.into())).unwrap();
    let release = client.newest_with(CONTENT_MANIFEST_ASSET, STABLE).await.unwrap();
    let package = release.iter().find(|asset| asset.name.ends_with(".enc")).unwrap();
    let file = world.dir.path().join("package.enc");
    world.cut_after(1_000_000);
    let mut told = vec![0];
    client.download_resuming(package, &file, package.size, |done| told.push(done)).await.unwrap();
    assert_eq!(fs::read(&file).unwrap(), fs::read(world.content().join("v1.0.0/art-1.0.0.enc")).unwrap());
    assert!(told.windows(2).all(|pair| pair[0] < pair[1]), "it never went back to the start");
    assert!(!file.with_extension("part").exists() && !world.content().join("cut-after").exists());

    // A launcher closed in the middle: the next one asks only for the rest.
    let half = fs::read(&file).unwrap()[..2_000_000].to_vec();
    fs::remove_file(&file).unwrap();
    fs::write(file.with_extension("part"), half).unwrap();
    let mut first = None;
    client.download_resuming(package, &file, package.size, |done| { first.get_or_insert(done); }).await.unwrap();
    assert!(first.unwrap() > 2_000_000);
    assert_eq!(fs::read(&file).unwrap().len() as u64, package.size);
}

#[tokio::test]
async fn a_changed_file_is_not_installed_and_the_old_one_stays() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1), own_species("one")]);
    world.sync().await.unwrap();
    world.publish("1.1.0", &[art(2), own_species("two")]);
    world.change_a_byte("1.1.0", "art-1.1.0.enc");
    assert_eq!(world.sync().await.unwrap(), installed(&["species"]), "the other package goes in");
    assert_eq!(world.picture().unwrap(), noise(1, 3_000_000));
    world.assert_clean();
    for _ in 0..2 {
        world.sync().await.unwrap();
    }
    let (outcome, told) = world.sync_as(GAME, false).await;
    assert_eq!((outcome.unwrap(), told), (Outcome::default(), vec![]), "not asked for forever");
    world.publish("1.1.1", &[art(3), own_species("two")]);
    assert!(world.sync().await.unwrap().installed.contains(&"art".to_string()));
    assert_eq!(world.picture().unwrap(), noise(3, 3_000_000));
}

#[tokio::test]
async fn a_changed_manifest_is_refused() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1)]);
    let path = world.content().join("v1.0.0").join(CONTENT_MANIFEST_ASSET);
    let mut manifest: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let engine = base64::engine::general_purpose::STANDARD;
    let payload = String::from_utf8(engine.decode(manifest["payload"].as_str().unwrap()).unwrap()).unwrap();
    manifest["payload"] = engine.encode(payload.replace("preview.10", "preview.11")).into();
    fs::write(&path, manifest.to_string()).unwrap();
    assert_eq!(world.sync().await.unwrap_err().code, code::BAD_SIGNATURE);
    assert!(world.picture().is_none());
}

#[tokio::test]
async fn with_another_key_nothing_is_installed() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1)]);
    let client = Client::new(&world.github(), CONTENT_REPOSITORY, Some(GITHUB_TOKEN.into())).unwrap();
    let (outcome, told) = world.sync_through(&client, &content_key(&OTHER_KEY), GAME, false, true).await;
    assert_eq!((outcome.unwrap(), told), (Outcome::default(), vec![]), "not even downloaded");

    world.publish_with("1.1.0", &[art(2)], &OTHER_KEY);
    assert_eq!(world.sync().await.unwrap(), Outcome::default());
    assert!(world.picture().is_none());
    world.assert_clean();
}

#[tokio::test]
async fn an_older_manifest_is_refused() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1)]);
    world.publish("1.1.0", &[art(2)]);
    world.sync().await.unwrap();
    fs::remove_dir_all(world.content().join("v1.1.0")).unwrap();
    assert_eq!(world.sync().await.unwrap(), Outcome::default());
    assert_eq!(world.picture().unwrap(), noise(2, 3_000_000));
}

#[tokio::test]
async fn what_the_player_did_with_a_species_stays() {
    let Some(world) = World::new() else { return };
    let store = SpeciesStore::new(&world.data);
    fs::create_dir_all(world.data.join("species").join(STONE)).unwrap();
    fs::write(world.data.join("species").join(STONE).join("species.yaml"), "the player's own").unwrap();
    world.publish("1.0.0", &[own_species("one")]);
    world.sync().await.unwrap();
    assert!(world.species_is_on(PEBBLE));
    assert_eq!(world.species(STONE).unwrap(), "the player's own");

    store.set_enabled(PEBBLE, false).unwrap();
    world.publish("1.1.0", &[own_species("two")]);
    world.sync().await.unwrap();
    assert!(world.species(PEBBLE).unwrap().ends_with("# two\n") && !world.species_is_on(PEBBLE), "updated, still off");

    store.remove(PEBBLE).unwrap();
    world.publish("1.2.0", &[own_species("three")]);
    assert_eq!(world.sync().await.unwrap(), installed(&["species"]));
    assert_eq!(world.species(PEBBLE), None, "removed, not put back");
    world.publish("1.3.0", &[own_species("four")]);
    world.sync().await.unwrap();
    assert_eq!((world.species(PEBBLE), world.species(STONE).unwrap().as_str()), (None, "the player's own"));
}

#[tokio::test]
async fn a_package_waits_for_a_newer_game_and_for_the_cards() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[Package { needs: &["cards"], ..art(1) }]);
    assert_eq!(world.sync_as("0.9.0-preview.9", true).await.0.unwrap(), Outcome::default());
    assert_eq!(world.sync_as(GAME, false).await.0.unwrap(), Outcome::default());
    assert_eq!(world.sync_as(GAME, true).await.0.unwrap(), installed(&["art"]));
    assert!(extras::mounted(&world.data, Some("0.9.0-preview.9")).is_empty(), "back to the previous game");
}

#[tokio::test]
async fn while_the_game_runs_it_is_downloaded_and_waits() {
    let Some(world) = World::new() else { return };
    world.publish("1.0.0", &[art(1)]);
    let client = Client::new(&world.github(), CONTENT_REPOSITORY, Some(GITHUB_TOKEN.into())).unwrap();
    let (outcome, _) = world.sync_through(&client, &content_key(&CONTENT_KEY), GAME, false, false).await;
    assert_eq!(outcome.unwrap(), Outcome { installed: vec![], waiting: true });
    assert!(world.picture().is_none());
    let (outcome, told) = world.sync_as(GAME, false).await;
    assert_eq!(outcome.unwrap(), installed(&["art"]));
    assert_eq!(told.len(), 1, "it was here already");
    world.assert_clean();
}

/// The whole way: launcher, gateway, GitHub.
#[tokio::test]
async fn through_the_gateway() {
    let Some(world) = World::new() else { return };
    if !has("node") {
        eprintln!("skipped: node is needed to run the gateway");
        return;
    }
    world.publish("1.0.0", &[art(1), own_species("one")]);
    let port = free_port();
    let program = std::process::Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beta-gateway/dev/serve.js"))
        .args(["--port", &port.to_string()])
        .env("BETA_KEY", KEY)
        .env("GITHUB_TOKEN", GITHUB_TOKEN)
        .env("GITHUB_REPO", REPO)
        .env("GITHUB_CONTENT_REPO", CONTENT_REPOSITORY)
        .env("GITHUB_API", world.github())
        .stdout(std::process::Stdio::null())
        .spawn();
    let _gateway = Child(program.unwrap());
    wait_for(port);
    let client = |key: &str| Client::new(&format!("http://127.0.0.1:{port}"), CONTENT_REPOSITORY, Some(key.into())).unwrap();
    let key = content_key(&CONTENT_KEY);
    let refused = world.sync_through(&client("not-the-beta-key"), &key, GAME, false, true).await.0;
    assert_eq!(refused.unwrap_err().code, code::AUTH);
    assert_eq!(world.sync_through(&client(KEY), &key, GAME, false, true).await.0.unwrap(), installed(&["art", "species"]));
    assert_eq!(world.picture().unwrap(), noise(1, 3_000_000));
}
