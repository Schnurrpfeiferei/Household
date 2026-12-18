//! The furniture of the houses (#257): what each piece is, how many tiles it
//! takes, whether it is a rug (which other pieces may stand on), whether a
//! new person has it, and what it is crafted from. Items come from the
//! world's pocket (`crate::world`). Wallpapers and floors are free.

/// The room is a square of tiles; a piece covers `width` by `depth` of them.
pub const ROOM: u32 = 12;
/// The most pieces one room holds.
pub const MAX_PIECES: usize = 64;

pub struct PieceDef {
    pub key: &'static str,
    pub width: u32,
    pub depth: u32,
    /// A rug lies on the floor: other pieces may stand on it, but not another rug.
    pub rug: bool,
    /// How many a new person owns.
    pub starter: u32,
    /// What crafting one takes from the pocket; empty for pieces that cannot be crafted.
    pub recipe: &'static [(&'static str, u32)],
}

const fn piece(
    key: &'static str,
    width: u32,
    depth: u32,
    starter: u32,
    recipe: &'static [(&'static str, u32)],
) -> PieceDef {
    PieceDef {
        key,
        width,
        depth,
        rug: false,
        starter,
        recipe,
    }
}

const fn rug(
    key: &'static str,
    width: u32,
    depth: u32,
    starter: u32,
    recipe: &'static [(&'static str, u32)],
) -> PieceDef {
    PieceDef {
        key,
        width,
        depth,
        rug: true,
        starter,
        recipe,
    }
}

pub const PIECES: &[PieceDef] = &[
    piece("bed_single", 2, 3, 1, &[("wood", 3), ("flower_white", 1)]),
    piece(
        "bed_double",
        3,
        3,
        0,
        &[("wood", 4), ("softwood", 2), ("flower_white", 2)],
    ),
    piece("table_round", 2, 2, 1, &[("wood", 3)]),
    piece("table_long", 3, 2, 0, &[("wood", 4), ("softwood", 2)]),
    piece("chair", 1, 1, 2, &[("wood", 2)]),
    piece("stool", 1, 1, 0, &[("softwood", 2)]),
    piece(
        "armchair",
        1,
        1,
        0,
        &[("softwood", 2), ("flower_violet", 1)],
    ),
    piece("sofa", 3, 1, 0, &[("softwood", 3), ("flower_yellow", 2)]),
    piece("bookshelf", 2, 1, 0, &[("wood", 4)]),
    piece("dresser", 2, 1, 0, &[("wood", 3), ("softwood", 1)]),
    piece("workbench", 2, 1, 1, &[("wood", 3), ("stone", 1)]),
    piece("lamp_floor", 1, 1, 1, &[("softwood", 1), ("copper_ore", 1)]),
    piece("plant_pot", 1, 1, 0, &[("clay", 1), ("flower_pink", 1)]),
    piece("flower_vase", 1, 1, 0, &[("clay", 1), ("flower_yellow", 2)]),
    piece(
        "fruit_bowl",
        1,
        1,
        0,
        &[("wood", 1), ("apple", 1), ("orange", 1), ("pear", 1)],
    ),
    piece("shell_lamp", 1, 1, 0, &[("shell_scallop", 2), ("coral", 1)]),
    piece(
        "fish_tank",
        2,
        1,
        0,
        &[("stone", 2), ("minnow", 1), ("koi", 1)],
    ),
    piece(
        "fossil_display",
        2,
        1,
        0,
        &[
            ("wood", 2),
            ("fossil_ammonite", 1),
            ("fossil_trilobite", 1),
            ("fossil_fern", 1),
        ],
    ),
    piece("fireplace", 2, 1, 0, &[("stone", 5), ("clay", 2)]),
    piece("stove", 2, 1, 0, &[("stone", 3), ("copper_ore", 2)]),
    piece("glowcap_lamp", 1, 1, 0, &[("glowcap", 3), ("softwood", 1)]),
    piece("moon_lamp", 1, 1, 0, &[("moonfish", 1), ("copper_ore", 1)]),
    rug(
        "rug_round",
        3,
        3,
        1,
        &[("flower_pink", 2), ("flower_white", 2)],
    ),
    rug(
        "rug_long",
        2,
        4,
        0,
        &[("flower_orange", 3), ("flower_yellow", 1)],
    ),
];

pub const WALLPAPERS: &[&str] = &[
    "cream",
    "mint",
    "rose",
    "sky",
    "sage",
    "lilac",
    "wood_panel",
    "night",
];
pub const FLOORS: &[&str] = &[
    "oak",
    "birch",
    "walnut",
    "tiles_white",
    "terracotta",
    "carpet_blue",
    "moss",
    "stone",
];
pub const DEFAULT_WALLPAPER: &str = "cream";
pub const DEFAULT_FLOOR: &str = "oak";

pub fn piece_def(key: &str) -> Option<&'static PieceDef> {
    PIECES.iter().find(|p| p.key == key)
}

/// A placed piece: its top-left tile and a quarter turn (0 to 3). An odd turn
/// swaps its width and depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement<'a> {
    pub piece: &'a str,
    pub x: u32,
    pub z: u32,
    pub turn: u32,
}

/// The tiles a placed piece covers, or None for an unknown piece, a bad turn
/// or a piece that leaves the room.
pub fn footprint(p: &Placement<'_>) -> Option<(&'static PieceDef, Vec<(u32, u32)>)> {
    let def = piece_def(p.piece)?;
    if p.turn > 3 {
        return None;
    }
    let (w, d) = if p.turn.is_multiple_of(2) {
        (def.width, def.depth)
    } else {
        (def.depth, def.width)
    };
    if p.x + w > ROOM || p.z + d > ROOM {
        return None;
    }
    let tiles = (p.x..p.x + w)
        .flat_map(|x| (p.z..p.z + d).map(move |z| (x, z)))
        .collect();
    Some((def, tiles))
}

/// Whether a layout fits: every piece known and inside the room, no two
/// pieces of the same layer on one tile, and at most [`MAX_PIECES`].
pub fn fits(layout: &[Placement<'_>]) -> bool {
    if layout.len() > MAX_PIECES {
        return false;
    }
    let mut taken = std::collections::HashSet::new();
    for p in layout {
        let Some((def, tiles)) = footprint(p) else {
            return false;
        };
        for (x, z) in tiles {
            if !taken.insert((def.rug, x, z)) {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(piece: &str, x: u32, z: u32, turn: u32) -> Placement<'_> {
        Placement { piece, x, z, turn }
    }

    #[test]
    fn pieces_stay_in_the_room() {
        assert!(fits(&[at("bed_single", 10, 9, 0)]));
        assert!(!fits(&[at("bed_single", 11, 9, 0)]));
        assert!(!fits(&[at("bed_single", 10, 10, 0)]));
        // Turned, the bed is three wide and two deep.
        assert!(fits(&[at("bed_single", 9, 10, 1)]));
        assert!(!fits(&[at("bed_single", 10, 10, 1)]));
        assert!(!fits(&[at("chair", 0, 0, 4)]));
        assert!(!fits(&[at("throne", 0, 0, 0)]));
    }

    #[test]
    fn pieces_do_not_overlap_but_may_stand_on_a_rug() {
        assert!(!fits(&[at("table_round", 0, 0, 0), at("chair", 1, 1, 0)]));
        assert!(fits(&[at("table_round", 0, 0, 0), at("chair", 2, 1, 0)]));
        assert!(fits(&[
            at("rug_round", 0, 0, 0),
            at("table_round", 0, 0, 0)
        ]));
        assert!(!fits(&[at("rug_round", 0, 0, 0), at("rug_long", 2, 2, 0)]));
    }

    #[test]
    fn every_recipe_uses_world_items() {
        for p in PIECES {
            assert!(!p.recipe.is_empty(), "{}", p.key);
            for (item, n) in p.recipe {
                assert!(*n > 0);
                assert!(
                    crate::world::WORLD_ITEMS.iter().any(|(k, _)| k == item),
                    "{} needs {item}",
                    p.key
                );
            }
        }
    }
}
