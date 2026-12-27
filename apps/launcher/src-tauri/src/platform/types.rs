use crate::content::InstallRecord;
use crate::store::Game;

pub struct Installed {
    pub game: Option<Game>,
    pub content_installed: bool,
    /// The card game's pack (content::has_card_pack): the Games page's card tile and the card mode need it.
    pub cards_installed: bool,
    pub record: Option<InstallRecord>,
    /// The game can open the new interface (game_interface).
    pub new_interface: bool,
}

#[allow(dead_code, reason = "each platform lists only the checks it makes")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayCheck {
    Running,
    Busy,
    Game,
    Content,
    Space,
}
