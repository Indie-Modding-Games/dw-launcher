use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, RANGE, USER_AGENT};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

use crate::failure::{code, Failure, Result};
use crate::manifest::{self, GameManifest, LAUNCHER_MANIFEST_ASSET, MANIFEST_ASSET};

const RETRY_WAITS: [Duration; 3] = [Duration::from_secs(1), Duration::from_secs(3), Duration::from_secs(8)];
/// A download that brings nothing for this long is dropped and tried again.
const STALLED: Duration = Duration::from_secs(60);

/// Which releases the player follows (settings/ keeps the choice): Stable, the published
/// versions only (the prereleases promoted after testing), or Testing, every new test version
/// too (the prerelease of every merge into main). Either way an update is only ever a newer version
/// (manifest::is_newer), so going back to Stable keeps a newer test version until a newer
/// stable one comes out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Testing,
}

impl UpdateChannel {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "stable" => Some(Self::Stable),
            "testing" => Some(Self::Testing),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Testing => "testing",
        }
    }
}

impl std::fmt::Display for UpdateChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub size: u64,
    /// The asset's URL on the release server (answers with the file when asked for
    /// application/octet-stream).
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

/// The published ones, newest first: GitHub lists the release marked as latest before newer ones.
fn newest_first(mut releases: Vec<ApiRelease>) -> Vec<ApiRelease> {
    releases.retain(|r| !r.draft);
    releases.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    releases
}

#[derive(Debug, Clone, Serialize)]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub manifest: GameManifest,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }
    pub fn launcher_manifest(&self) -> Option<&Asset> {
        self.asset(LAUNCHER_MANIFEST_ASSET)
    }
}

pub struct Client {
    http: reqwest::Client,
    api: String,
    repository: String,
    /// The beta key, sent as a bearer to the release server only.
    key: Option<String>,
}

fn status_failure(status: StatusCode, what: &str) -> Failure {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => {
            Failure::new(code::AUTH, format!("{what}: HTTP {}", status.as_u16()))
        }
        _ => Failure::new(code::NETWORK, format!("{what}: HTTP {}", status.as_u16())),
    }
}

fn network(error: reqwest::Error) -> Failure {
    Failure::new(code::NETWORK, crate::log::redact(&error.without_url().to_string()))
}

/// Only https, or plain http to this computer (the tests' fake server): the key and the
/// packages never travel in the clear.
pub fn is_trusted_transport(api: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(api) else { return false };
    match url.scheme() {
        "https" => true,
        "http" => matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")),
        _ => false,
    }
}

impl Client {
    pub fn new(api: &str, repository: &str, key: Option<String>) -> Result<Self> {
        if !is_trusted_transport(api) {
            return Err(Failure::new(code::NETWORK, format!("{api} is not https")));
        }
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static(concat!("dwe-launcher/", env!("CARGO_PKG_VERSION"))));
        headers.insert("X-GitHub-Api-Version", HeaderValue::from_static("2022-11-28"));
        let http = reqwest::Client::builder()
            .default_headers(headers)
            .connect_timeout(std::time::Duration::from_secs(15))
            .build()
            .map_err(network)?;
        Ok(Self { http, api: api.trim_end_matches('/').to_string(), repository: repository.to_string(), key: key.filter(|k| !k.is_empty()) })
    }

    /// The headers a request needs: the key (as a bearer) when there is one.
    pub fn auth_headers(&self) -> Vec<(String, String)> {
        self.key.iter().map(|k| (AUTHORIZATION.to_string(), format!("Bearer {k}"))).collect()
    }

    /// Whether the URL is on the release server: the only place the key may be sent to.
    pub fn serves(&self, url: &str) -> bool {
        url.starts_with(&format!("{}/", self.api))
    }

    fn get(&self, url: &str, accept: &'static str) -> reqwest::RequestBuilder {
        let mut request = self.http.get(url).header(ACCEPT, accept);
        if let Some(key) = &self.key {
            request = request.bearer_auth(key);
        }
        request
    }

    /// The newest release of the channel whose game manifest has a package for this computer,
    /// with that manifest read.
    pub async fn latest(&self, channel: UpdateChannel) -> Result<Release> {
        self.latest_for(&manifest::platform_key(), channel).await
    }

    /// The newest release of the channel whose game manifest has a package for the computer
    /// `platform` (manifest::platform_key). A release made for other computers only is skipped,
    /// so an update for one system never hides the last one for another.
    ///
    /// Testing: the newest release of any kind (the test builds are prereleases). Stable: the
    /// newest release that is not a prerelease, from the listing or else from /releases/latest;
    /// while no stable release exists at all (the listing has none and /releases/latest is 404),
    /// the Testing choice, so the testers of the first builds keep getting them.
    pub async fn latest_for(&self, platform: &str, channel: UpdateChannel) -> Result<Release> {
        let url = format!("{}/repos/{}/releases?per_page=20", self.api, self.repository);
        let response = self.get(&url, "application/vnd.github+json").send().await.map_err(network)?;
        if !response.status().is_success() {
            return Err(status_failure(response.status(), "releases"));
        }
        let releases: Vec<ApiRelease> = response.json().await.map_err(network)?;
        let releases = newest_first(releases);
        let none = || Failure::new(code::NO_RELEASE, platform.to_string());
        if channel == UpdateChannel::Stable {
            for release in releases.iter().filter(|r| !r.prerelease) {
                if let Some(found) = self.with_package(release, platform).await? {
                    return Ok(found);
                }
            }
            match self.newest_stable().await? {
                Some(release) => return self.with_package(&release, platform).await?.ok_or_else(none),
                // A stable release in the listing, none for this computer: no fallback either.
                None if releases.iter().any(|r| !r.prerelease) => return Err(none()),
                None => {}
            }
        }
        for release in &releases {
            if let Some(found) = self.with_package(release, platform).await? {
                return Ok(found);
            }
        }
        Err(none())
    }

    /// The files of the channel's newest release that has one named `file`.
    pub async fn newest_with(&self, file: &str, channel: UpdateChannel) -> Result<Vec<Asset>> {
        let url = format!("{}/repos/{}/releases?per_page=20", self.api, self.repository);
        let response = self.get(&url, "application/vnd.github+json").send().await.map_err(network)?;
        if !response.status().is_success() {
            return Err(status_failure(response.status(), "releases"));
        }
        let releases: Vec<ApiRelease> = response.json().await.map_err(network)?;
        let followed = |r: &ApiRelease| channel == UpdateChannel::Testing || !r.prerelease;
        let found = newest_first(releases).into_iter().find(|r| followed(r) && r.assets.iter().any(|a| a.name == file));
        found.map(|r| r.assets).ok_or_else(|| Failure::new(code::NO_RELEASE, file.to_string()))
    }

    /// GET /releases/latest: the newest release that is not a prerelease, or None (404) while
    /// there is none.
    async fn newest_stable(&self) -> Result<Option<ApiRelease>> {
        let url = format!("{}/repos/{}/releases/latest", self.api, self.repository);
        let response = self.get(&url, "application/vnd.github+json").send().await.map_err(network)?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            status if status.is_success() => {
                let release: ApiRelease = response.json().await.map_err(network)?;
                Ok((!release.draft && !release.prerelease).then_some(release))
            }
            status => Err(status_failure(status, "latest release")),
        }
    }

    /// The release with its game manifest read, when that manifest has a package for `platform`
    /// and the release holds that package's file. A release gets its computers one at a time (the
    /// slow ones join a published release later), so a manifest being replaced (its old address
    /// answers 404) or one naming a file not uploaded yet is a release still being completed: it is
    /// skipped, and the computer stays on the newest release that has its package.
    async fn with_package(&self, release: &ApiRelease, platform: &str) -> Result<Option<Release>> {
        let Some(manifest_asset) = release.assets.iter().find(|a| a.name == MANIFEST_ASSET) else {
            return Ok(None);
        };
        let Some(text) = self.fetch_text_if_there(manifest_asset).await? else {
            return Ok(None);
        };
        let manifest = manifest::parse(&text)?;
        let Some(package) = manifest.package(platform) else {
            return Ok(None);
        };
        if !release.assets.iter().any(|a| a.name == package.asset) {
            return Ok(None);
        }
        let release = release.clone();
        Ok(Some(Release {
            name: release.name.filter(|n| !n.is_empty()).unwrap_or_else(|| release.tag_name.clone()),
            tag: release.tag_name,
            notes: release.body.unwrap_or_default(),
            prerelease: release.prerelease,
            published_at: release.published_at,
            manifest,
            assets: release.assets,
        }))
    }

    /// The key goes only to the release server: a file whose URL points elsewhere is refused.
    fn check_asset_url(&self, asset: &Asset) -> Result<()> {
        if self.serves(&asset.url) {
            Ok(())
        } else {
            Err(Failure::new(code::BAD_MANIFEST, format!("{} is not on {}", asset.name, self.api)))
        }
    }

    /// The file's text, or None when the release server no longer has it at that address.
    async fn fetch_text_if_there(&self, asset: &Asset) -> Result<Option<String>> {
        self.check_asset_url(asset)?;
        let response = self.get(&asset.url, "application/octet-stream").send().await.map_err(network)?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            status if status.is_success() => Ok(Some(response.text().await.map_err(network)?)),
            status => Err(status_failure(status, &asset.name)),
        }
    }

    pub async fn fetch_text(&self, asset: &Asset) -> Result<String> {
        self.check_asset_url(asset)?;
        let response = self.get(&asset.url, "application/octet-stream").send().await.map_err(network)?;
        if !response.status().is_success() {
            return Err(status_failure(response.status(), &asset.name));
        }
        response.text().await.map_err(network)
    }

    /// Downloads a file to dest (through dest.part, renamed at the end), reporting the bytes done
    /// and the total.
    pub async fn download(
        &self,
        asset: &Asset,
        dest: &Path,
        cancel: &AtomicBool,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<()> {
        self.check_asset_url(asset)?;
        let response = self.get(&asset.url, "application/octet-stream").send().await.map_err(network)?;
        if !response.status().is_success() {
            return Err(status_failure(response.status(), &asset.name));
        }
        let total = response.content_length().unwrap_or(asset.size);
        let partial = dest.with_extension("part");
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let mut file = tokio::fs::File::create(&partial).await?;
        let mut done = 0u64;
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            if cancel.load(Ordering::SeqCst) {
                drop(file);
                let _ = tokio::fs::remove_file(&partial).await;
                return Err(Failure::cancelled());
            }
            let chunk = chunk.map_err(network)?;
            file.write_all(&chunk).await?;
            done += chunk.len() as u64;
            progress(done, total);
        }
        file.flush().await?;
        file.sync_all().await?;
        drop(file);
        tokio::fs::rename(&partial, dest).await?;
        Ok(())
    }

    /// As download, for a file of `size` bytes: what dest.part already has is not asked for again, and
    /// a connection that drops is tried again while it brings something.
    pub async fn download_resuming(&self, asset: &Asset, dest: &Path, size: u64, mut progress: impl FnMut(u64)) -> Result<()> {
        self.check_asset_url(asset)?;
        let partial = dest.with_extension("part");
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let mut waits = RETRY_WAITS.iter();
        loop {
            let before = length_of(&partial).await;
            match self.continue_download(asset, &partial, size, &mut progress).await {
                Ok(()) => break,
                Err(failure) if failure.code != code::NETWORK => return Err(failure),
                Err(failure) => {
                    if length_of(&partial).await > before {
                        waits = RETRY_WAITS.iter();
                    }
                    let Some(wait) = waits.next() else { return Err(failure) };
                    tokio::time::sleep(*wait).await;
                }
            }
        }
        tokio::fs::rename(&partial, dest).await?;
        Ok(())
    }

    async fn continue_download(&self, asset: &Asset, partial: &Path, size: u64, progress: &mut impl FnMut(u64)) -> Result<()> {
        let mut done = length_of(partial).await;
        if done == size && size > 0 {
            return Ok(());
        }
        if done > size {
            tokio::fs::remove_file(partial).await?;
            done = 0;
        }
        let mut request = self.get(&asset.url, "application/octet-stream");
        if done > 0 {
            request = request.header(RANGE, format!("bytes={done}-"));
        }
        let response = tokio::time::timeout(STALLED, request.send()).await.map_err(|_| stalled(asset))?.map_err(network)?;
        if response.status() == StatusCode::RANGE_NOT_SATISFIABLE {
            tokio::fs::remove_file(partial).await?;
            return Err(Failure::new(code::BAD_CHECKSUM, format!("{}: less than {size} bytes", asset.name)));
        }
        if !response.status().is_success() {
            return Err(status_failure(response.status(), &asset.name));
        }
        // A server that sends the whole file again starts it over.
        let resumed = response.status() == StatusCode::PARTIAL_CONTENT;
        done = if resumed { done } else { 0 };
        let mut file = tokio::fs::OpenOptions::new().create(true).append(resumed).write(true).truncate(!resumed).open(partial).await?;
        let mut stream = response.bytes_stream();
        while let Some(chunk) = tokio::time::timeout(STALLED, stream.next()).await.map_err(|_| stalled(asset))? {
            let chunk = chunk.map_err(network)?;
            done += chunk.len() as u64;
            if done > size {
                drop(file);
                let _ = tokio::fs::remove_file(partial).await;
                return Err(Failure::new(code::BAD_CHECKSUM, format!("{}: more than {size} bytes", asset.name)));
            }
            file.write_all(&chunk).await?;
            progress(done);
        }
        file.flush().await?;
        file.sync_all().await?;
        if done < size {
            return Err(Failure::new(code::NETWORK, format!("{}: {done} of {size} bytes", asset.name)));
        }
        Ok(())
    }
}

async fn length_of(file: &Path) -> u64 {
    tokio::fs::metadata(file).await.map_or(0, |found| found.len())
}

fn stalled(asset: &Asset) -> Failure {
    Failure::new(code::NETWORK, format!("{}: no answer in time", asset.name))
}

/// Whether a download that failed with the release listing kept from an earlier look is worth
/// one more try with a fresh listing: a file uploaded again gets a new address, so the kept one
/// answers "not found" (AUTH, from the gateway's 404) or the updater finds nothing there. A bad
/// signature, a cancel or a full disc are not about the listing.
pub fn worth_reading_again(failure: &Failure) -> bool {
    [code::NETWORK, code::AUTH, code::NO_RELEASE, code::BAD_MANIFEST].contains(&failure.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_listing_is_read_again_once() {
        for stale in [code::NETWORK, code::AUTH, code::NO_RELEASE, code::BAD_MANIFEST] {
            assert!(worth_reading_again(&Failure::new(stale, "")), "{stale}");
        }
        for other in [code::BAD_SIGNATURE, code::CANCELLED, code::NO_SPACE, code::IO, code::NO_SIGNING_KEY] {
            assert!(!worth_reading_again(&Failure::new(other, "")), "{other}");
        }
    }

    #[test]
    fn the_newest_goes_first_wherever_it_is_listed() {
        let listing = serde_json::json!([
            { "tag_name": "v0.9.0-preview.10", "published_at": "2026-12-26T07:59:03Z" },
            { "tag_name": "draft", "draft": true },
            { "tag_name": "v0.9.0-preview.12", "prerelease": true, "published_at": "2026-12-26T19:50:02Z" },
            { "tag_name": "v0.9.0-preview.11", "prerelease": true, "published_at": "2026-12-26T14:56:40Z" },
        ]);
        let tags: Vec<String> = newest_first(serde_json::from_value(listing).unwrap()).into_iter().map(|r| r.tag_name).collect();
        assert_eq!(tags, ["v0.9.0-preview.12", "v0.9.0-preview.11", "v0.9.0-preview.10"]);
    }

    #[test]
    fn only_https_or_this_computer() {
        assert!(is_trusted_transport("https://api.github.com"));
        assert!(is_trusted_transport("http://127.0.0.1:8765"));
        assert!(is_trusted_transport("http://localhost:1"));
        assert!(!is_trusted_transport("http://example.com"));
        assert!(!is_trusted_transport("ftp://127.0.0.1"));
        assert!(Client::new("http://example.com", "o/r", None).is_err());
    }

    #[test]
    fn the_channels_keep_their_names() {
        for channel in [UpdateChannel::Stable, UpdateChannel::Testing] {
            let text = serde_json::to_string(&channel).unwrap();
            assert_eq!(text, format!("\"{channel}\""));
            assert_eq!(serde_json::from_str::<UpdateChannel>(&text).unwrap(), channel);
            assert_eq!(UpdateChannel::parse(channel.as_str()), Some(channel));
        }
        assert_eq!(UpdateChannel::default(), UpdateChannel::Stable);
        assert_eq!(UpdateChannel::parse("beta"), None);
    }
}
