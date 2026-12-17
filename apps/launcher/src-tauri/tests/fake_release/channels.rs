use super::*;

#[tokio::test]
async fn each_computer_gets_the_newest_release_made_for_it() {
    let routes: Routes = Arc::default();
    let base = serve(routes.clone());
    let api = format!("/repos/{REPO}/releases");
    // The newest release has a Linux package only; the one before it has every computer's.
    let releases = serde_json::json!([listed(&base, "v0.1.0-beta.2", true, 1), listed(&base, "v0.1.0-beta.1", true, 2)]);
    {
        let mut routes = routes.lock().unwrap();
        routes.insert(format!("{api}?per_page=20"), releases.to_string().into_bytes());
        routes.insert(format!("{api}/assets/1"), manifest_for("0.1.0-beta.2", &["linux-x86_64"]));
        let every = ["linux-x86_64", "windows-x86_64", "darwin-aarch64", "darwin-x86_64"];
        routes.insert(format!("{api}/assets/2"), manifest_for("0.1.0-beta.1", &every));
    }
    let client = Client::new(&base, REPO, Some(KEY.into())).unwrap();
    assert_eq!(client.latest_for("linux-x86_64", TESTING).await.unwrap().tag, "v0.1.0-beta.2");
    let windows = client.latest_for("windows-x86_64", TESTING).await.unwrap();
    assert_eq!(windows.tag, "v0.1.0-beta.1");
    assert_eq!(windows.manifest.package("windows-x86_64").unwrap().asset, "dwe-game-0.1.0-beta.1-windows-x86_64.tar.xz");
    assert_eq!(client.latest_for("darwin-aarch64", TESTING).await.unwrap().tag, "v0.1.0-beta.1");
    assert_eq!(client.latest_for("windows-aarch64", TESTING).await.unwrap_err().code, code::NO_RELEASE);
}

#[tokio::test]
async fn each_channel_gets_its_own_releases() {
    let routes: Routes = Arc::default();
    let base = serve(routes.clone());
    let api = format!("/repos/{REPO}/releases");
    let here = platform_key();
    let here = here.as_str();
    let client = Client::new(&base, REPO, Some(KEY.into())).unwrap();
    let set = |listing: serde_json::Value, manifests: &[(u64, Vec<u8>)], latest: Option<serde_json::Value>| {
        let mut routes = routes.lock().unwrap();
        routes.clear();
        routes.insert(format!("{api}?per_page=20"), listing.to_string().into_bytes());
        for (id, manifest) in manifests {
            routes.insert(format!("{api}/assets/{id}"), manifest.clone());
        }
        if let Some(latest) = latest {
            routes.insert(format!("{api}/latest"), latest.to_string().into_bytes());
        }
    };

    // Test versions newer than the stable ones: Testing takes the newest test version, Stable the
    // newest stable one.
    set(
        serde_json::json!([listed(&base, "v0.3.0-beta.2", true, 1), listed(&base, "v0.2.0", false, 2),
            listed(&base, "v0.2.0-beta.1", true, 3), listed(&base, "v0.1.0", false, 4)]),
        &[(1, manifest_for("0.3.0-beta.2", &[here])), (2, manifest_for("0.2.0", &[here])),
            (3, manifest_for("0.2.0-beta.1", &[here])), (4, manifest_for("0.1.0", &[here]))],
        None,
    );
    let testing = client.latest(TESTING).await.unwrap();
    assert_eq!(testing.tag, "v0.3.0-beta.2");
    assert!(testing.prerelease);
    let stable = client.latest(STABLE).await.unwrap();
    assert_eq!(stable.tag, "v0.2.0");
    assert!(!stable.prerelease);
    // A stable release with no package for a computer: Stable has nothing for it (no test version).
    set(
        serde_json::json!([listed(&base, "v0.3.0-beta.2", true, 1), listed(&base, "v0.2.0", false, 2)]),
        &[(1, manifest_for("0.3.0-beta.2", &["other-computer", here])), (2, manifest_for("0.2.0", &[here]))],
        None,
    );
    assert_eq!(client.latest_for("other-computer", STABLE).await.unwrap_err().code, code::NO_RELEASE);
    assert_eq!(client.latest_for("other-computer", TESTING).await.unwrap().tag, "v0.3.0-beta.2");

    // No stable release yet (none listed, /releases/latest is 404): Stable follows the test versions.
    let only_tests = serde_json::json!([listed(&base, "v0.1.0-beta.2", true, 1), listed(&base, "v0.1.0-beta.1", true, 2)]);
    let test_manifests = [(1, manifest_for("0.1.0-beta.2", &[here])), (2, manifest_for("0.1.0-beta.1", &[here]))];
    set(only_tests.clone(), &test_manifests, None);
    assert_eq!(client.latest(STABLE).await.unwrap().tag, "v0.1.0-beta.2");
    assert_eq!(client.latest(TESTING).await.unwrap().tag, "v0.1.0-beta.2");

    // A stable release beyond the listing (/releases/latest answers it): Stable takes it...
    let mut with_stable = test_manifests.to_vec();
    with_stable.push((9, manifest_for("0.0.9", &[here])));
    set(only_tests.clone(), &with_stable, Some(listed(&base, "v0.0.9", false, 9)));
    assert_eq!(client.latest(STABLE).await.unwrap().tag, "v0.0.9");
    assert_eq!(client.latest(TESTING).await.unwrap().tag, "v0.1.0-beta.2");
    // ...and when it has no package for this computer, there is no release: a stable release
    // exists, so Stable does not fall back to the test versions.
    with_stable.pop();
    with_stable.push((9, manifest_for("0.0.9", &["other-computer"])));
    set(only_tests, &with_stable, Some(listed(&base, "v0.0.9", false, 9)));
    assert_eq!(client.latest(STABLE).await.unwrap_err().code, code::NO_RELEASE);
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
        let listing = serde_json::json!([newest, listed_with(&base, "v0.1.0-beta.1", true, 2, "0.1.0-beta.1", &every)]);
        routes.insert(format!("{api}?per_page=20"), listing.to_string().into_bytes());
        routes.insert(format!("{api}/assets/2"), manifest_for("0.1.0-beta.1", &every));
        if let Some(manifest) = manifest {
            routes.insert(format!("{api}/assets/1"), manifest);
        }
    };

    // The macOS package is named before its file is there: the Mac stays on the release before.
    let newest = listed_with(&base, "v0.1.0-beta.2", true, 1, "0.1.0-beta.2", &["linux-x86_64", "windows-x86_64"]);
    set(newest.clone(), Some(manifest_for("0.1.0-beta.2", &every)));
    assert_eq!(client.latest_for("darwin-aarch64", TESTING).await.unwrap().tag, "v0.1.0-beta.1");
    assert_eq!(client.latest_for("linux-x86_64", TESTING).await.unwrap().tag, "v0.1.0-beta.2");

    // The manifest is being replaced (its listed address answers 404): every computer stays on the
    // release before until the next look.
    set(newest, None);
    assert_eq!(client.latest_for("linux-x86_64", TESTING).await.unwrap().tag, "v0.1.0-beta.1");
}
