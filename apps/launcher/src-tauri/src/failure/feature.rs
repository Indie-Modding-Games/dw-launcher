#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    GamePackage,
    LauncherUpdate,
    TeamPacks,
    PhoneGraphics,
    Reports,
    Logs,
}

impl Feature {
    pub fn detail(self) -> &'static str {
        match self {
            Feature::GamePackage => "android",
            Feature::LauncherUpdate => "launcher update",
            Feature::TeamPacks => "packs",
            Feature::PhoneGraphics => "graphics",
            Feature::Reports => "reports",
            Feature::Logs => "logs",
        }
    }
}
