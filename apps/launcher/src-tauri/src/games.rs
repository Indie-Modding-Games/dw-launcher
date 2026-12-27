//! The games the Games page lists (apps/docs/modules/apps/launcher.md#games): each one's tile state comes from the
//! content the player's discs installed, and the ones that can be played start the same game program, the card
//! expansion in its own mode.

use serde::{Deserialize, Serialize};

use crate::failure::{code, Failure, Result};
use crate::platform::Installed;

/// The game's --mode switch: the game starts in that mode instead of the first game's title.
pub const MODE_FLAG: &str = "--mode";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameId {
    #[default]
    Base,
    Cards,
    Dungeons,
    Continent,
}

/// What a tile says and offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TileState {
    /// Its content is in place: it can be played.
    Available,
    /// It needs the player's disc of that game, read the same way as the first game's.
    NeedsDisc,
    /// Not made yet.
    Soon,
}

/// What a game needs before it can be played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Needs {
    BaseDisc,
    CardDisc,
    NotMadeYet,
}

struct Entry {
    id: GameId,
    needs: Needs,
    /// The game's mode switch value; none starts the first game.
    mode: Option<&'static str>,
}

const GAMES: [Entry; 4] = [
    Entry { id: GameId::Base, needs: Needs::BaseDisc, mode: None },
    Entry { id: GameId::Cards, needs: Needs::CardDisc, mode: Some("cards") },
    Entry { id: GameId::Dungeons, needs: Needs::NotMadeYet, mode: None },
    Entry { id: GameId::Continent, needs: Needs::NotMadeYet, mode: None },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameTile {
    pub id: GameId,
    pub state: TileState,
}

fn entry(id: GameId) -> &'static Entry {
    GAMES.iter().find(|e| e.id == id).unwrap_or(&GAMES[0])
}

fn state_of(entry: &Entry, installed: &Installed) -> TileState {
    let present = match entry.needs {
        Needs::BaseDisc => installed.content_installed,
        Needs::CardDisc => installed.cards_installed,
        Needs::NotMadeYet => return TileState::Soon,
    };
    if present {
        TileState::Available
    } else {
        TileState::NeedsDisc
    }
}

/// Every game's tile, in the page's order.
pub fn tiles(installed: &Installed) -> Vec<GameTile> {
    GAMES.iter().map(|e| GameTile { id: e.id, state: state_of(e, installed) }).collect()
}

/// The game's arguments that start this game, once its content is in place. The first game's own content is checked
/// by every platform's start, since every mode runs on it.
pub fn start_args(id: GameId, installed: &Installed) -> Result<Vec<String>> {
    let entry = entry(id);
    match state_of(entry, installed) {
        TileState::Soon => Err(Failure::new(code::UNSUPPORTED, "")),
        TileState::NeedsDisc if entry.needs == Needs::CardDisc => Err(Failure::new(code::NEEDS_CARD_DISC, "")),
        _ => Ok(entry.mode.map(|mode| vec![MODE_FLAG.to_string(), mode.to_string()]).unwrap_or_default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(base: bool, cards: bool) -> Installed {
        Installed { game: None, content_installed: base, cards_installed: cards, record: None, new_interface: false }
    }

    fn states(installed: &Installed) -> Vec<(GameId, TileState)> {
        tiles(installed).into_iter().map(|t| (t.id, t.state)).collect()
    }

    #[test]
    fn the_card_tile_follows_the_card_pack_and_the_later_parts_stay_coming() {
        use GameId::*;
        use TileState::*;
        assert_eq!(states(&installed(true, false)), [(Base, Available), (Cards, NeedsDisc), (Dungeons, Soon), (Continent, Soon)]);
        assert_eq!(states(&installed(true, true)), [(Base, Available), (Cards, Available), (Dungeons, Soon), (Continent, Soon)]);
        assert_eq!(states(&installed(false, true))[0], (Base, NeedsDisc));
    }

    #[test]
    fn the_card_expansion_starts_in_its_mode_once_its_disc_is_read() {
        assert_eq!(start_args(GameId::Base, &installed(true, false)).unwrap(), Vec::<String>::new());
        assert_eq!(start_args(GameId::Cards, &installed(true, true)).unwrap(), ["--mode", "cards"]);
        assert_eq!(start_args(GameId::Cards, &installed(true, false)).unwrap_err().code, code::NEEDS_CARD_DISC);
        assert_eq!(start_args(GameId::Dungeons, &installed(true, true)).unwrap_err().code, code::UNSUPPORTED);
    }

    #[test]
    fn tiles_reach_the_page_with_its_names() {
        let json = serde_json::to_string(&tiles(&installed(true, false))).unwrap();
        assert!(json.starts_with(r#"[{"id":"base","state":"available"},{"id":"cards","state":"needs-disc"}"#), "{json}");
        assert_eq!(serde_json::from_str::<GameId>(r#""cards""#).unwrap(), GameId::Cards);
    }
}
