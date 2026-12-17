//! What may move between friends and what friends may see (#285): checked by
//! the Hub, and by an instance before it takes anything from a person.

use game::house::{FLOORS, Placement, WALLPAPERS, fits, piece_def};
use game::quests::{CATALOG, LEVEL_CAP};
use game::world::WORLD_ITEMS;

use crate::hub::{MAX_GIFT_COUNT, Showcase, TradeItem, TradeKind};

/// Whether `item` names something that exists, in an amount that may move.
pub fn valid_trade_item(item: &TradeItem) -> bool {
    let known = match item.kind {
        TradeKind::Piece => piece_def(&item.key).is_some(),
        TradeKind::Creature => CATALOG.creature(&item.key).is_some() && item.count == 1,
        TradeKind::Item => WORLD_ITEMS.iter().any(|(key, _)| *key == item.key),
    };
    known && (1..=MAX_GIFT_COUNT).contains(&item.count)
}

pub fn valid_showcase(showcase: &Showcase) -> bool {
    let house = &showcase.house;
    let placements: Vec<Placement<'_>> = house
        .pieces
        .iter()
        .map(|p| Placement {
            piece: &p.piece,
            x: p.x,
            z: p.z,
            turn: p.turn,
        })
        .collect();
    WALLPAPERS.contains(&house.wallpaper.as_str())
        && FLOORS.contains(&house.floor.as_str())
        && fits(&placements)
        && showcase.creatures.len() <= CATALOG.creatures.len()
        && showcase
            .creatures
            .iter()
            .all(|c| CATALOG.creature(&c.species).is_some() && (1..=LEVEL_CAP).contains(&c.level))
}
