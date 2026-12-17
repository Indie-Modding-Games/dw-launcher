use super::*;

pub(super) fn package(dir: &Path, name: &str, marker: &str) -> PathBuf {
    let archive = dir.join(format!("{name}.tar.xz"));
    let mut builder = tar::Builder::new(xz2::write::XzEncoder::new(File::create(&archive).unwrap(), 1));
    let exe = std::env::consts::EXE_SUFFIX;
    for (path, body) in [(format!("bin/dwe-game{exe}"), marker), (format!("bin/dwx{exe}"), "dwx"), ("EXTRACTOR_VERSION".into(), "13\n")] {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder.append_data(&mut header, format!("{name}/{path}"), body.as_bytes()).unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap();
    archive
}

pub(super) struct Signer(minisign::KeyPair);

impl Signer {
    pub(super) fn new() -> Self {
        Signer(minisign::KeyPair::generate_unencrypted_keypair().unwrap())
    }
    pub(super) fn public(&self) -> String {
        base64::engine::general_purpose::STANDARD.encode(self.0.pk.to_box().unwrap().to_string())
    }
    pub(super) fn sign(&self, data: &[u8]) -> String {
        let signature = minisign::sign(Some(&self.0.pk), &self.0.sk, Cursor::new(data), None, None).unwrap();
        base64::engine::general_purpose::STANDARD.encode(signature.to_string())
    }
}

pub(super) fn sha256(data: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Publishes a release with the package bytes as served (served may differ from signed, to fake
/// a tampered download).
pub(super) fn publish(routes: &Routes, base: &str, version: &str, signed: &[u8], served: &[u8], signer: &Signer) {
    let asset = format!("dwe-game-{version}-{}.tar.xz", platform_key());
    let manifest = serde_json::json!({
        "schema": 1, "version": version, "commit": "abc", "extractor_version": 13,
        "packages": { platform_key(): { "asset": asset, "size": served.len(), "sha256": sha256(signed), "signature": signer.sign(signed) } }
    });
    let api = format!("/repos/{REPO}/releases");
    let releases = serde_json::json!([
        { "tag_name": "draft", "draft": true, "assets": [] },
        { "tag_name": format!("v{version}"), "name": format!("Beta {version}"), "body": "## Changes\n- Faster", "prerelease": true,
          "assets": [
            { "id": 1, "name": "game-manifest.json", "size": 1, "url": format!("{base}{api}/assets/1") },
            { "id": 2, "name": asset, "size": served.len(), "url": format!("{base}{api}/assets/2") } ] }
    ]);
    let mut routes = routes.lock().unwrap();
    routes.insert(format!("{api}?per_page=20"), releases.to_string().into_bytes());
    routes.insert(format!("{api}/assets/1"), manifest.to_string().into_bytes());
    routes.insert(format!("{api}/assets/2"), served.to_vec());
}

/// A release listing entry for the channel tests: its game manifest is at assets/<id>.
/// A listed release with its game-manifest.json (asset id) and the package files manifest_for(<tag without v>, ...)
/// names for the usual computers.
pub(super) fn listed(base: &str, tag: &str, prerelease: bool, id: u64) -> serde_json::Value {
    let here = platform_key();
    let platforms = ["linux-x86_64", "windows-x86_64", "darwin-aarch64", "darwin-x86_64", "other-computer", here.as_str()];
    listed_with(base, tag, prerelease, id, tag.trim_start_matches('v'), &platforms)
}

/// A listed release with its game-manifest.json and only the package files of these computers uploaded.
pub(super) fn listed_with(base: &str, tag: &str, prerelease: bool, id: u64, version: &str, platforms: &[&str]) -> serde_json::Value {
    let api = format!("/repos/{REPO}/releases");
    let mut assets = vec![serde_json::json!({ "id": id, "name": "game-manifest.json", "size": 1, "url": format!("{base}{api}/assets/{id}") })];
    for (n, platform) in platforms.iter().enumerate() {
        let name = format!("dwe-game-{version}-{platform}.tar.xz");
        assets.push(serde_json::json!({ "id": id * 100 + n as u64, "name": name, "size": 1, "url": format!("{base}{api}/assets/{}", id * 100 + n as u64) }));
    }
    serde_json::json!({ "tag_name": tag, "prerelease": prerelease, "assets": assets })
}

/// A game manifest with a package for each of the computers.
pub(super) fn manifest_for(version: &str, platforms: &[&str]) -> Vec<u8> {
    let packages: serde_json::Map<String, serde_json::Value> = platforms
        .iter()
        .map(|p| {
            let package = serde_json::json!({ "asset": format!("dwe-game-{version}-{p}.tar.xz"), "size": 1,
                "sha256": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08", "signature": "c2ln" });
            (p.to_string(), package)
        })
        .collect();
    serde_json::json!({ "schema": 1, "version": version, "extractor_version": 13, "packages": packages }).to_string().into_bytes()
}


/// A test's private release server with its routes, the signer of its packages and the data folder to install into.
pub(super) struct Published {
    pub(super) dir: tempfile::TempDir,
    pub(super) data: PathBuf,
    pub(super) routes: Routes,
    pub(super) base: String,
    pub(super) signer: Signer,
    pub(super) key: minisign_verify::PublicKey,
}

impl Published {
    pub(super) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let routes: Routes = Arc::default();
        let base = serve(routes.clone());
        let signer = Signer::new();
        let key = verify::public_key(&signer.public()).unwrap();
        Self { dir, data, routes, base, signer, key }
    }
}

/// Installs the newest test release, checked with the key.
pub(super) async fn install_latest(
    client: &Client,
    data: &Path,
    key: Option<&minisign_verify::PublicKey>,
) -> dwe_launcher::failure::Result<dwe_launcher::store::Game> {
    let release = client.latest(TESTING).await.unwrap();
    updates::install_game(client, &release, data, key, &AtomicBool::new(false), |_, _, _| {}).await
}
