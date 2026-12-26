use super::AppState;
use crate::auto_update::LastCheck;
use crate::extras::CONTENT_REPOSITORY;
use crate::failure::{Failure, Result};
use crate::log_line;
use crate::releases::{Client, Release};

impl AppState {
    pub fn client(&self) -> Result<Client> {
        let settings = self.settings();
        Client::new(&settings.api_base, &settings.repository, self.beta_key.get())
    }

    /// The team's own content, on the same server and with the same key as the game.
    pub fn content_client(&self) -> Result<Client> {
        Client::new(&self.settings().api_base, CONTENT_REPOSITORY, self.beta_key.get())
    }

    // Kept for the update that follows, unless the channel changed meanwhile.
    pub async fn latest_release(&self) -> Result<Release> {
        let asked = self.channel();
        let release = self.client()?.latest(asked).await?;
        if self.channel() == asked {
            *self.release.lock().unwrap() = Some(release.clone());
        }
        Ok(release)
    }

    pub async fn cached_or_latest(&self) -> Result<(Release, bool)> {
        let cached = self.release.lock().unwrap().clone();
        match cached {
            Some(release) => Ok((release, true)),
            None => self.latest_release().await.map(|release| (release, false)),
        }
    }

    // A file uploaded again since the kept listing has a new address.
    pub async fn read_releases_again(&self, failure: &Failure) -> Result<Release> {
        log_line!("the download failed ({}): reading the releases again", failure.code);
        *self.release.lock().unwrap() = None;
        self.latest_release().await
    }

    pub fn record_check(&self, next: impl FnOnce(&LastCheck) -> LastCheck) {
        let mut settings = self.settings.lock().unwrap();
        let previous = settings.last_check.clone().unwrap_or_default();
        settings.last_check = Some(next(&previous));
        if let Err(failure) = settings.save() {
            log_line!("the last check was not saved: {failure}");
        }
    }
}
