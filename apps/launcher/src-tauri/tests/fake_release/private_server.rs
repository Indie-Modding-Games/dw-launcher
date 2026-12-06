use super::*;

#[tokio::test]
async fn updates_from_a_private_release_server() {
    let server = Published::new();
    let (dir, data, routes, base, signer) = (server.dir.path(), &server.data, &server.routes, &server.base, &server.signer);
    let key = Some(&server.key);

    let first = fs::read(package(dir, "dwe-a", "first")).unwrap();
    publish(routes, base, "0.1.0-beta.1", &first, &first, signer);

    // Without the key the releases are not shown.
    let anonymous = Client::new(base, REPO, None).unwrap();
    assert_eq!(anonymous.latest(TESTING).await.unwrap_err().code, code::AUTH);

    let client = Client::new(base, REPO, Some(KEY.into())).unwrap();
    let release = client.latest(TESTING).await.unwrap();
    assert_eq!(release.tag, "v0.1.0-beta.1");
    assert_eq!(release.notes, "## Changes\n- Faster");
    assert!(updates::is_update(&release, None));

    // No key in the build: nothing is installed.
    assert_eq!(install_latest(&client, data, None).await.unwrap_err().code, code::NO_SIGNING_KEY);

    let mut stages = Vec::new();
    let never = AtomicBool::new(false);
    let game = updates::install_game(&client, &release, data, key, &never, |stage, _, _| stages.push(stage)).await.unwrap();
    assert_eq!(fs::read_to_string(game.game_program()).unwrap(), "first");
    assert_eq!(game.extractor_version, Some(13));
    assert!(stages.contains(&updates::Stage::Download) && stages.contains(&updates::Stage::Install));
    assert!(!updates::is_update(&release, Some(&game)));
    assert!(!data.join("downloads").read_dir().unwrap().any(|_| true));

    // A tampered download is refused and the game stays as it was.
    let second = fs::read(package(dir, "dwe-b", "second")).unwrap();
    let mut tampered = second.clone();
    *tampered.last_mut().unwrap() ^= 1;
    publish(routes, base, "0.1.0-beta.2", &second, &tampered, signer);
    assert!(updates::is_update(&client.latest(TESTING).await.unwrap(), Some(&game)));
    assert_eq!(install_latest(&client, data, key).await.unwrap_err().code, code::BAD_CHECKSUM);
    assert_eq!(GameStore::new(data).current().unwrap().version, "0.1.0-beta.1");

    // Signed by someone else: refused too.
    publish(routes, base, "0.1.0-beta.2", &second, &second, &Signer::new());
    assert_eq!(install_latest(&client, data, key).await.unwrap_err().code, code::BAD_SIGNATURE);

    // The real update: installed, the old version kept for a rollback.
    publish(routes, base, "0.1.0-beta.2", &second, &second, signer);
    let game = install_latest(&client, data, key).await.unwrap();
    assert_eq!(fs::read_to_string(game.game_program()).unwrap(), "second");
    let store = GameStore::new(data);
    assert!(store.has_previous());
    assert_eq!(store.rollback().unwrap().version, "0.1.0-beta.1");
}

#[tokio::test]
async fn the_key_never_leaves_the_release_server() {
    let routes: Routes = Arc::default();
    let base = serve(routes.clone());
    let api = format!("/repos/{REPO}/releases");
    let releases = serde_json::json!([{ "tag_name": "v1", "assets": [
        { "id": 1, "name": "game-manifest.json", "size": 1, "url": "http://localhost:9/elsewhere" } ] }]);
    routes.lock().unwrap().insert(format!("{api}?per_page=20"), releases.to_string().into_bytes());
    let client = Client::new(&base, REPO, Some(KEY.into())).unwrap();
    assert_eq!(client.latest(TESTING).await.unwrap_err().code, code::BAD_MANIFEST);
}

#[tokio::test]
async fn the_key_is_not_sent_where_a_download_redirects() {
    let server = Published::new();
    let (routes, base) = (&server.routes, &server.base);
    let stored: Routes = Arc::default();
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let storage = serve_storage(stored.clone(), seen.clone());

    // The gateway's answer for the package: a 302 to a short-lived link on the storage host.
    let package_bytes = fs::read(package(server.dir.path(), "dwe-r", "redirected")).unwrap();
    publish(routes, base, "0.3.0", &package_bytes, &package_bytes, &server.signer);
    stored.lock().unwrap().insert("/signed/package?sig=short".into(), package_bytes.clone());
    let mut redirect = REDIRECT.to_vec();
    redirect.extend_from_slice(format!("{storage}/signed/package?sig=short").as_bytes());
    routes.lock().unwrap().insert(format!("/repos/{REPO}/releases/assets/2"), redirect);

    let client = Client::new(base, REPO, Some(KEY.into())).unwrap();
    let game = install_latest(&client, &server.data, Some(&server.key)).await.unwrap();
    assert_eq!(fs::read_to_string(game.game_program()).unwrap(), "redirected");
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 1, "the package came from the storage host");
    assert!(!requests[0].to_ascii_lowercase().contains("authorization"), "{}", requests[0]);
    assert!(!requests[0].contains(KEY));
}

