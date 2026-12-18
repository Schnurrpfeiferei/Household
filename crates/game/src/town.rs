//! The decorations of the towns (#314): what can be placed on the island, in
//! which group the editor shows it, the island's bounds and the most pieces
//! one town holds. Everything is free to place: decorating is for fun.

use crate::protocol::town::{TownLayout, TownPiece};

/// The most decorations one town holds.
pub const MAX_TOWN_PIECES: usize = 300;
/// Half the island's width (x) and depth (z) in metres; nothing is placed beyond.
pub const TOWN_HALF: (f64, f64) = (70.0, 56.0);

pub struct TownDef {
    pub key: &'static str,
    pub group: &'static str,
}

const fn def(key: &'static str, group: &'static str) -> TownDef {
    TownDef { key, group }
}

pub const TOWN_PIECES: &[TownDef] = &[
    def("house_cottage", "houses"),
    def("house_cabin", "houses"),
    def("house_windmill", "houses"),
    def("house_bakery", "houses"),
    def("house_tower", "houses"),
    def("house_treehouse", "houses"),
    def("house_mushroom", "houses"),
    def("house_lighthouse", "houses"),
    def("lamp_post", "village"),
    def("bench", "village"),
    def("well", "village"),
    def("market_stall", "village"),
    def("mailbox", "village"),
    def("signpost", "village"),
    def("fence", "village"),
    def("barrel", "village"),
    def("crate_stack", "village"),
    def("cart", "village"),
    def("picnic_table", "village"),
    def("campfire", "village"),
    def("creature_statue", "village"),
    def("flower_bed", "garden"),
    def("hedge", "garden"),
    def("garden_arch", "garden"),
    def("haybale", "garden"),
    def("scarecrow", "garden"),
    def("pumpkin_patch", "garden"),
    def("oak", "nature"),
    def("pine", "nature"),
    def("palm", "nature"),
    def("cherry_tree", "nature"),
    def("birch", "nature"),
    def("maple_autumn", "nature"),
    def("bush", "nature"),
    def("boulder", "nature"),
    def("rock", "nature"),
    def("mushroom", "nature"),
];

pub fn town_def(key: &str) -> Option<&'static TownDef> {
    TOWN_PIECES.iter().find(|d| d.key == key)
}

/// Whether a placed piece is known, on the island and turned one of the eight ways.
pub fn placeable(piece: &TownPiece) -> bool {
    town_def(&piece.piece).is_some()
        && piece.x.is_finite()
        && piece.z.is_finite()
        && piece.x.abs() <= TOWN_HALF.0
        && piece.z.abs() <= TOWN_HALF.1
        && piece.turn < 8
}

/// Whether a whole town may be stored.
pub fn valid_town(layout: &TownLayout) -> bool {
    layout.pieces.len() <= MAX_TOWN_PIECES && layout.pieces.iter().all(placeable)
}

/// The town a new person starts with: lamps and benches around the square, a
/// well, a market corner, a garden by the manor and a few trees, so the
/// village looks lived in before anyone decorates.
pub fn starter_town() -> TownLayout {
    let p = |piece: &str, x: f64, z: f64, turn: u32| TownPiece {
        piece: piece.to_owned(),
        x,
        z,
        turn,
    };
    TownLayout {
        pieces: vec![
            p("lamp_post", 6.5, 6.5, 0),
            p("lamp_post", -6.5, 6.5, 0),
            p("lamp_post", 6.5, -6.5, 0),
            p("lamp_post", -6.5, -6.5, 0),
            p("bench", 0.0, 7.5, 4),
            p("bench", -7.5, 0.5, 2),
            p("bench", 7.5, 0.5, 6),
            p("well", -10.5, 2.5, 0),
            p("market_stall", 9.0, 11.0, 7),
            p("crate_stack", 11.5, 12.5, 0),
            p("barrel", 6.8, 12.6, 0),
            p("cart", 13.0, 9.0, 3),
            p("mailbox", 3.4, -11.0, 0),
            p("flower_bed", -4.2, -11.2, 0),
            p("flower_bed", 4.2, -19.8, 0),
            p("hedge", -5.5, -19.0, 2),
            p("hedge", 5.5, -19.0, 2),
            p("garden_arch", 0.0, -9.5, 0),
            p("signpost", 3.2, 5.8, 1),
            p("picnic_table", -12.0, 9.0, 1),
            p("creature_statue", -3.0, 10.5, 0),
            p("cherry_tree", -18.0, -9.5, 0),
            p("cherry_tree", 18.5, -5.0, 3),
            p("birch", -20.0, 12.0, 0),
            p("maple_autumn", 19.5, 13.5, 0),
            p("pumpkin_patch", -16.0, -13.0, 0),
            p("scarecrow", -14.0, -15.0, 1),
            p("haybale", -18.5, -15.5, 2),
            p("fence", -12.5, -17.5, 0),
            p("fence", -16.5, -17.5, 0),
            p("campfire", 6.0, 22.0, 0),
            p("house_windmill", -25.0, 3.0, 2),
            p("house_lighthouse", 12.0, 48.0, 0),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_starter_town_is_valid() {
        assert!(valid_town(&starter_town()));
    }

    #[test]
    fn unknown_far_or_wrongly_turned_pieces_are_refused() {
        let ok = TownPiece {
            piece: "bench".to_owned(),
            x: 1.0,
            z: 2.0,
            turn: 3,
        };
        assert!(placeable(&ok));
        assert!(!placeable(&TownPiece {
            piece: "castle".to_owned(),
            ..ok.clone()
        }));
        assert!(!placeable(&TownPiece {
            x: 90.0,
            ..ok.clone()
        }));
        assert!(!placeable(&TownPiece {
            z: f64::NAN,
            ..ok.clone()
        }));
        assert!(!placeable(&TownPiece { turn: 8, ..ok }));
        let full = TownLayout {
            pieces: vec![starter_town().pieces[0].clone(); MAX_TOWN_PIECES + 1],
        };
        assert!(!valid_town(&full));
    }
}
