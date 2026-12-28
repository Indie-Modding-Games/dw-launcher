use std::path::Path;
use std::time::Duration;

use reqwest::StatusCode;
use ring::rand::{SecureRandom, SystemRandom};

use super::folder::{mark_sent, pending};
use crate::log_line;

/// For one run, against a server on this computer (apps/crash-reports/dev/serve.js).
const SERVER_ENV: &str = "DWE_LAUNCHER_CRASH_REPORTS";
const BUILT_IN: Option<&str> = option_env!("DWE_LAUNCHER_CRASH_REPORTS");
/// Without the letters and digits that look alike when a player copies them by hand.
const CODE_LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// None in a build without the server's address: then nothing is asked, shown or sent.
pub fn server() -> Option<String> {
    if cfg!(target_os = "android") {
        return None;
    }
    let from_env = std::env::var(SERVER_ENV).ok();
    from_env.as_deref().or(BUILT_IN).map(|url| url.trim().trim_end_matches('/')).filter(|url| !url.is_empty()).map(String::from)
}

fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let _ = SystemRandom::new().fill(&mut bytes);
    bytes
}

pub fn new_code() -> String {
    random::<4>().iter().map(|byte| CODE_LETTERS[(byte % 32) as usize] as char).collect()
}

/// Says that two reports come from the same computer, and nothing else.
pub fn new_player() -> String {
    random::<16>().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Sends what is waiting; what the server does not take now waits for the next start.
pub async fn send_pending(data: &Path, key: Option<String>) {
    let Some(server) = server() else { return };
    let waiting = pending(data);
    if waiting.is_empty() {
        return;
    }
    let client = reqwest::Client::builder()
        .user_agent(concat!("dwe-launcher/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .build();
    let Ok(client) = client else { return };
    for (folder, report) in waiting {
        let request = client.post(format!("{server}/v1/crashes")).bearer_auth(key.as_deref().unwrap_or_default()).json(&report);
        match request.send().await.map(|response| response.status()) {
            Ok(StatusCode::OK) => {
                log_line!("crash report {} sent", report.code);
                mark_sent(&folder);
            }
            // It would be refused every time.
            Ok(status @ (StatusCode::BAD_REQUEST | StatusCode::PAYLOAD_TOO_LARGE)) => {
                log_line!("crash report {} refused: {status}", report.code);
                mark_sent(&folder);
            }
            Ok(status) => {
                log_line!("crash report {} waits: {status}", report.code);
                return;
            }
            Err(error) => {
                log_line!("crash report {} waits: {}", report.code, error.without_url());
                return;
            }
        }
    }
}
