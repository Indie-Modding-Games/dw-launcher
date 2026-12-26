use super::*;

#[tokio::test]
async fn each_computer_gets_the_newest_release_made_for_it() {
    let routes: Routes = Arc::default();
    let base = serve(routes.clone());
    let api = format!("/repos/{REPO}/releases");
    // The newest release has a Linux package only; the one before it has every computer's.
    let releases = serde_json::json!([listed(&base, "v0.1.0-beta.2", false, 1), listed(&base, "v0.1.0-beta.1", false, 2)]);
    {
        let mut routes = routes.lock().unwrap();
        routes.insert(format!("{api}?per_page=50"), releases.to_string().into_bytes());
        routes.insert(format!("{api}/assets/1"), manifest_for("0.1.0-beta.2", &["linux-x86_64"]));
        let every = ["linux-x86_64", "windows-x86_64", "darwin-aarch64", "darwin-x86_64"];
        routes.insert(format!("{api}/assets/2"), manifest_for("0.1.0-beta.1", &every));
    }
    let client = Client::new(&base, REPO, Some(KEY.into())).unwrap();
    assert_eq!(client.latest_for("linux-x86_64").await.unwrap().tag, "v0.1.0-beta.2");
    let windows = client.latest_for("windows-x86_64").await.unwrap();
    assert_eq!(windows.tag, "v0.1.0-beta.1");
    assert_eq!(windows.manifest.package("windows-x86_64").unwrap().asset, "dwe-game-0.1.0-beta.1-windows-x86_64.tar.xz");
    assert_eq!(client.latest_for("darwin-aarch64").await.unwrap().tag, "v0.1.0-beta.1");
    assert_eq!(client.latest_for("windows-aarch64").await.unwrap_err().code, code::NO_RELEASE);
}

#[tokio::test]
async fn a_withdrawn_release_is_offered_to_nobody() {
    let routes: Routes = Arc::default();
    let base = serve(routes.clone());
    let api = format!("/repos/{REPO}/releases");
    let client = Client::new(&base, REPO, Some(KEY.into())).unwrap();
    let set = |listing: serde_json::Value| {
        let mut routes = routes.lock().unwrap();
        routes.insert(format!("{api}?per_page=50"), listing.to_string().into_bytes());
        routes.insert(format!("{api}/assets/1"), manifest_for("0.3.0", &[platform_key().as_str()]));
        routes.insert(format!("{api}/assets/2"), manifest_for("0.2.0", &[platform_key().as_str()]));
    };
    set(serde_json::json!([listed(&base, "v0.3.0", false, 1), listed(&base, "v0.2.0", false, 2)]));
    assert_eq!(client.latest().await.unwrap().tag, "v0.3.0");
    set(serde_json::json!([listed(&base, "v0.3.0", true, 1), listed(&base, "v0.2.0", false, 2)]));
    assert_eq!(client.latest().await.unwrap().tag, "v0.2.0");
    assert!(client.newest_with("game-manifest.json").await.unwrap().iter().any(|asset| asset.id == 2));
    set(serde_json::json!([listed(&base, "v0.3.0", true, 1)]));
    assert_eq!(client.latest().await.unwrap_err().code, code::NO_RELEASE);
}

#[tokio::test]
async fn a_release_still_being_completed_is_skipped() {
    let routes: Routes = Arc::default();
    let base = serve(routes.clone());
    let api = format!("/repos/{REPO}/releases");
    let every = ["linux-x86_64", "windows-x86_64", "darwin-aarch64"];
    let client = Client::new(&base, REPO, Some(KEY.into())).unwrap();
    let set = |newest: serde_json::Value, manifest: Option<Vec<u8>>| {
        let mut routes = routes.lock().unwrap();
        routes.clear();
        let listing = serde_json::json!([newest, listed_with(&base, "v0.1.0-beta.1", false, 2, "0.1.0-beta.1", &every)]);
        routes.insert(format!("{api}?per_page=50"), listing.to_string().into_bytes());
        routes.insert(format!("{api}/assets/2"), manifest_for("0.1.0-beta.1", &every));
        if let Some(manifest) = manifest {
            routes.insert(format!("{api}/assets/1"), manifest);
        }
    };

    // The macOS package is named before its file is there: the Mac stays on the release before.
    let newest = listed_with(&base, "v0.1.0-beta.2", false, 1, "0.1.0-beta.2", &["linux-x86_64", "windows-x86_64"]);
    set(newest.clone(), Some(manifest_for("0.1.0-beta.2", &every)));
    assert_eq!(client.latest_for("darwin-aarch64").await.unwrap().tag, "v0.1.0-beta.1");
    assert_eq!(client.latest_for("linux-x86_64").await.unwrap().tag, "v0.1.0-beta.2");

    // The manifest is being replaced (its listed address answers 404): every computer stays on the
    // release before until the next look.
    set(newest, None);
    assert_eq!(client.latest_for("linux-x86_64").await.unwrap().tag, "v0.1.0-beta.1");
}
