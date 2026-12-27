use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Interface {
    New,
    Classic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetFor {
    /// The game keeps opening with the classic one until the player picks another.
    Nobody,
    /// Only who chose neither an interface nor a look of the classic one, which the game asks on its first start.
    WhoNeverPicked,
    /// Everybody who did not choose an interface, once.
    EverybodyOnce,
}

/// What the game opens with, for the page. Other: an interface of the community, picked inside the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shown {
    New,
    Classic,
    Other,
}
