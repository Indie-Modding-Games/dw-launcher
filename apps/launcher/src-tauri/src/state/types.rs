use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::addons;
use crate::beta_key::BetaKey;
use crate::extras::ContentKey;
use crate::platform::PendingLauncher;
use crate::releases::Release;
use crate::settings::Settings;
use crate::system_check::GraphicsCheck;

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub busy: AtomicBool,
    pub cancel: Arc<AtomicBool>,
    pub release: Mutex<Option<Release>>,
    pub beta_key: BetaKey,
    pub game_running: AtomicBool,
    pub addons: addons::Runtime,
    pub run_marker: Option<addons::RunMarker>,
    pub launcher_ready: Mutex<Option<String>>,
    pub launcher_pending: Mutex<Option<PendingLauncher>>,
    // Held while a check runs, so Play waits for the one the page started.
    pub graphics: tokio::sync::Mutex<Option<KeptGraphics>>,
    /// Held while the game starts and while the team's content is swapped in.
    pub play_gate: tokio::sync::Mutex<()>,
    /// One sync of the team's content at a time.
    pub extras: tokio::sync::Mutex<()>,
    pub content_key: Option<ContentKey>,
    pub auto_start_ran: AtomicBool,
    pub auto_start_cancelled: AtomicBool,
}

pub type KeptGraphics = (PathBuf, bool, GraphicsCheck);

impl AppState {
    pub fn new(settings: Settings, addons: addons::Runtime, run_marker: Option<addons::RunMarker>) -> Self {
        Self {
            settings: Mutex::new(settings),
            busy: AtomicBool::new(false),
            cancel: Arc::new(AtomicBool::new(false)),
            release: Mutex::new(None),
            beta_key: BetaKey::from_build(),
            game_running: AtomicBool::new(false),
            addons,
            run_marker,
            launcher_ready: Mutex::new(None),
            launcher_pending: Mutex::new(None),
            graphics: tokio::sync::Mutex::new(None),
            play_gate: tokio::sync::Mutex::new(()),
            extras: tokio::sync::Mutex::new(()),
            content_key: ContentKey::from_build(),
            auto_start_ran: AtomicBool::new(false),
            auto_start_cancelled: AtomicBool::new(false),
        }
    }
}
