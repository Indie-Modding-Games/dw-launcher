use super::*;

const GITHUB_TOKEN: &str = "placeholder-github-token";
// The key before the last change: launchers that still carry it keep working.
const PREVIOUS_KEY: &str = "placeholder-previous-beta-key-0123456789";

/// The fake GitHub and the gateway in front of it, stopped when the test ends.
struct Servers {
    github: String,
    gateway: String,
    _programs: (Child, Child),
}

/// The real path: the launcher's client → the gateway (worker.js under node) → a fake GitHub
/// (tools/fake_release_server.py, which redirects every file to its storage host and refuses
/// a storage request that carries a key). Skipped where node or python3 is missing; the
/// launcher image has both.
#[tokio::test]
async fn through_the_beta_gateway() {
    if !has("node") || !has("python3") {
        eprintln!("skipped: node and python3 are needed to run the gateway and the fake GitHub");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let signer = Signer::new();
    let key = verify::public_key(&signer.public()).unwrap();
    let (github_port, gateway_port) = (free_port(), free_port());
    let github = format!("http://127.0.0.1:{github_port}");
    write_beta_release(dir.path(), &github, &signer);
    let servers = start_servers(dir.path(), github_port, gateway_port);
    let gateway = servers.gateway.clone();

    refuses_old_and_wrong_keys(&gateway).await;
    // The key: the release, every file on the gateway, the game installed through a redirect
    // to the storage host (which refuses any request that carries a key).
    let client = Client::new(&gateway, REPO, Some(KEY.into())).unwrap();
    let release = client.latest(TESTING).await.unwrap();
    assert_eq!(release.tag, "v0.4.0-beta.1");
    assert_eq!(release.notes, "## Through the gateway");
    assert!(release.assets.iter().all(|a| a.url.starts_with(&format!("{gateway}/"))), "{:?}", release.assets);
    let game = install_latest(&client, &data, Some(&key)).await.unwrap();
    assert_eq!(fs::read_to_string(game.game_program()).unwrap(), "through the gateway");

    downloads_the_launcher_bundle(&client, &release, dir.path(), &servers).await;
    stable_follows_the_test_versions_until_its_own(&client, dir.path(), &signer, &gateway, &game).await;
}

/// Writes a game release in the fake GitHub's folder: the package, signed, and its manifest.
fn write_game_release(dir: &Path, version: &str, package_name: &str, marker: &str, signer: &Signer) -> PathBuf {
    let folder = dir.join(format!("releases/v{version}"));
    fs::create_dir_all(&folder).unwrap();
    let game_package = fs::read(package(dir, package_name, marker)).unwrap();
    let asset = format!("dwe-game-{version}-{}.tar.xz", platform_key());
    fs::write(folder.join(&asset), &game_package).unwrap();
    let manifest = serde_json::json!({
        "schema": 1, "version": version, "commit": "abc", "extractor_version": 13,
        "packages": { platform_key(): { "asset": asset, "size": game_package.len(), "sha256": sha256(&game_package), "signature": signer.sign(&game_package) } }
    });
    fs::write(folder.join("game-manifest.json"), manifest.to_string()).unwrap();
    folder
}

/// One release: the game package, its manifest, a launcher bundle and its latest.json, which
/// names the bundle by its GitHub API URL (as the release workflow writes it).
fn write_beta_release(dir: &Path, github: &str, signer: &Signer) {
    let folder = write_game_release(dir, "0.4.0-beta.1", "dwe-g", "through the gateway", signer);
    fs::write(folder.join("dwe-launcher.AppImage"), b"new launcher").unwrap();
    fs::write(folder.join("notes.md"), "## Through the gateway").unwrap();
    // The fake server numbers files 1000 + their place by name: dwe-game, dwe-launcher, game-manifest, latest.
    let launcher_api_url = format!("{github}/repos/{REPO}/releases/assets/1001");
    let latest = serde_json::json!({ "version": "9.0.0", "notes": "", "pub_date": "2026-11-04T12:00:00Z",
        "platforms": { "linux-x86_64": { "signature": "c2ln", "url": launcher_api_url } } });
    fs::write(folder.join("latest.json"), latest.to_string()).unwrap();
}

fn start_servers(dir: &Path, github_port: u16, gateway_port: u16) -> Servers {
    let launcher = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let github = format!("http://127.0.0.1:{github_port}");
    let fake_github = Child(
        std::process::Command::new("python3")
            .arg(launcher.join("tools/fake_release_server.py"))
            .arg(dir.join("releases"))
            .args(["--port", &github_port.to_string(), "--token", GITHUB_TOKEN, "--repo", REPO])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    );
    let gateway = Child(
        std::process::Command::new("node")
            .arg(launcher.join("../beta-gateway/dev/serve.js"))
            .args(["--port", &gateway_port.to_string()])
            .env("BETA_KEY", KEY)
            .env("BETA_KEY_PREVIOUS", PREVIOUS_KEY)
            .env("GITHUB_TOKEN", GITHUB_TOKEN)
            .env("GITHUB_REPO", REPO)
            .env("GITHUB_API", &github)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    );
    wait_for(github_port);
    wait_for(gateway_port);
    Servers { github, gateway: format!("http://127.0.0.1:{gateway_port}"), _programs: (fake_github, gateway) }
}

/// No key or a wrong one (an old launcher's after the key changed twice): the "update the
/// launcher" failure. The previous key still opens the releases.
async fn refuses_old_and_wrong_keys(gateway: &str) {
    for wrong in [None, Some("not-the-beta-key".to_string()), Some(GITHUB_TOKEN.to_string())] {
        let refused = Client::new(gateway, REPO, wrong).unwrap().latest(TESTING).await.unwrap_err();
        assert_eq!(refused.code, code::AUTH);
    }
    let previous = Client::new(gateway, REPO, Some(PREVIOUS_KEY.into())).unwrap();
    assert_eq!(previous.latest(TESTING).await.unwrap().tag, "v0.4.0-beta.1");
}

/// latest.json: its bundle now on the gateway, and the bundle downloads through it.
async fn downloads_the_launcher_bundle(client: &Client, release: &dwe_launcher::releases::Release, dir: &Path, servers: &Servers) {
    let gateway = &servers.gateway;
    let text = client.fetch_text(release.launcher_manifest().unwrap()).await.unwrap();
    let served: serde_json::Value = serde_json::from_str(&text).unwrap();
    let bundle_url = served["platforms"]["linux-x86_64"]["url"].as_str().unwrap().to_string();
    assert_eq!(bundle_url, format!("{gateway}/repos/{REPO}/releases/assets/1001"));
    assert!(client.serves(&bundle_url));
    let bundle = dwe_launcher::releases::Asset { id: 1001, name: "dwe-launcher.AppImage".into(), size: 12, url: bundle_url };
    let file = dir.join("bundle");
    client.download(&bundle, &file, &AtomicBool::new(false), |_, _| {}).await.unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"new launcher");
    assert!(!text.contains(GITHUB_TOKEN) && !text.contains(&servers.github));
}

/// Only a test version so far: /releases/latest is 404 through the gateway, and Stable follows
/// the test versions. A stable release comes out: Stable takes it (from the listing, or from
/// /releases/latest while the gateway keeps the listing it read), Testing keeps the newer test
/// version, and the installed test version gets no downgrade.
async fn stable_follows_the_test_versions_until_its_own(
    client: &Client,
    dir: &Path,
    signer: &Signer,
    gateway: &str,
    game: &dwe_launcher::store::Game,
) {
    assert_eq!(client.latest(STABLE).await.unwrap().tag, "v0.4.0-beta.1");
    write_game_release(dir, "0.3.0", "dwe-s", "stable", signer);
    let release = client.latest(STABLE).await.unwrap();
    assert_eq!(release.tag, "v0.3.0");
    assert!(!release.prerelease);
    assert!(release.assets.iter().all(|a| a.url.starts_with(&format!("{gateway}/"))), "{:?}", release.assets);
    assert!(!updates::is_update(&release, Some(game)));
    assert_eq!(client.latest(TESTING).await.unwrap().tag, "v0.4.0-beta.1");
}
