//! What the island gives (#255): the things a person finds in the world and
//! which kind of gathering spot gives each. The app draws the spots; the
//! server only accepts an item from a spot of the right kind, each spot once
//! a day, and a limited number a day.

/// A kind of gathering spot, the part of a spot key before the first `:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotKind {
    Fruit,
    Flower,
    Shell,
    Wood,
    Stone,
    Fossil,
    Mushroom,
    Fish,
}

impl SpotKind {
    pub const ALL: [Self; 8] = [
        Self::Fruit,
        Self::Flower,
        Self::Shell,
        Self::Wood,
        Self::Stone,
        Self::Fossil,
        Self::Mushroom,
        Self::Fish,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fruit => "fruit",
            Self::Flower => "flower",
            Self::Shell => "shell",
            Self::Wood => "wood",
            Self::Stone => "stone",
            Self::Fossil => "fossil",
            Self::Mushroom => "mushroom",
            Self::Fish => "fish",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == text)
    }
}

/// Every item the world gives, with the kind of spot it comes from.
pub const WORLD_ITEMS: &[(&str, SpotKind)] = &[
    ("apple", SpotKind::Fruit),
    ("orange", SpotKind::Fruit),
    ("pear", SpotKind::Fruit),
    ("flower_pink", SpotKind::Flower),
    ("flower_yellow", SpotKind::Flower),
    ("flower_white", SpotKind::Flower),
    ("flower_violet", SpotKind::Flower),
    ("flower_orange", SpotKind::Flower),
    ("shell_scallop", SpotKind::Shell),
    ("shell_conch", SpotKind::Shell),
    ("sand_dollar", SpotKind::Shell),
    ("coral", SpotKind::Shell),
    ("wood", SpotKind::Wood),
    ("softwood", SpotKind::Wood),
    ("stone", SpotKind::Stone),
    ("clay", SpotKind::Stone),
    ("copper_ore", SpotKind::Stone),
    ("fossil_ammonite", SpotKind::Fossil),
    ("fossil_trilobite", SpotKind::Fossil),
    ("fossil_fern", SpotKind::Fossil),
    ("glowcap", SpotKind::Mushroom),
    ("minnow", SpotKind::Fish),
    ("trout", SpotKind::Fish),
    ("carp", SpotKind::Fish),
    ("koi", SpotKind::Fish),
    ("catfish", SpotKind::Fish),
    ("sardine", SpotKind::Fish),
    ("mackerel", SpotKind::Fish),
    ("sea_bass", SpotKind::Fish),
    ("pufferfish", SpotKind::Fish),
    ("moonfish", SpotKind::Fish),
];

/// How many things one person may gather in a day, so that a client cannot
/// fill a pocket by inventing spots.
pub const DAILY_GATHERS: u32 = 120;

/// The kind of spot of a valid spot key: `<kind>:<name>`, the name 1 to 32
/// lower case letters, digits, `_` and `:`.
pub fn spot_kind(spot: &str) -> Option<SpotKind> {
    let (kind, name) = spot.split_once(':')?;
    let fine = !name.is_empty()
        && name.len() <= 32
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b':');
    if fine { SpotKind::parse(kind) } else { None }
}

/// Whether `item` can come from `spot`.
pub fn gives(spot: &str, item: &str) -> bool {
    spot_kind(spot).is_some_and(|kind| WORLD_ITEMS.iter().any(|(k, s)| *k == item && *s == kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_gives_only_items_of_its_kind() {
        assert!(gives("fruit:12", "apple"));
        assert!(gives("fish:pier:3", "sardine"));
        assert!(!gives("fruit:12", "trout"));
        assert!(!gives("gold:1", "apple"));
        assert!(!gives("fruit:", "apple"));
        assert!(!gives("fruit:Big", "apple"));
        assert!(!gives(&format!("fruit:{}", "a".repeat(33)), "apple"));
        assert!(!gives("fruit:1", "diamond"));
    }

    #[test]
    fn every_kind_gives_something() {
        for kind in SpotKind::ALL {
            assert!(WORLD_ITEMS.iter().any(|(_, k)| *k == kind), "{kind:?}");
        }
    }
}
