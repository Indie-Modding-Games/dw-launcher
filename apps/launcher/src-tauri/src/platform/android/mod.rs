mod install;
mod packs;
mod phone_graphics;
mod play;
mod sharing;
mod startup;

use super::{GamePackage, LauncherUpdate};

pub type PendingLauncher = ();

pub struct AndroidPlatform;

impl GamePackage for AndroidPlatform {}
impl LauncherUpdate for AndroidPlatform {}
