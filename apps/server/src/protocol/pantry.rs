//! The pantry: names of staples (salt, pepper, oils) that a recipe does not
//! put on a shopping list. A person has one, and so has every household.
//!
//! A pantry starts with the default staples in the caller's language the first
//! time it is used. After that it is whatever people made of it: an emptied
//! pantry stays empty until it is reset.

use serde::{Deserialize, Serialize};

use crate::protocol::task::TaskSpace;

pub const PANTRY_PATH: &str = "/api/pantry";

pub fn pantry_staple_path(staple: u64) -> String {
    format!("{PANTRY_PATH}/{staple}")
}

/// Puts the pantry of a space back to the default list.
pub const PANTRY_RESET_PATH: &str = "/api/pantry/reset";

/// Longest staple name, in Unicode scalar values.
pub const MAX_STAPLE_CHARS: usize = 100;

/// A staple name that is empty, too long, or has control characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StapleProblem;

/// Trims and collapses white space, and checks the name.
pub fn tidy_staple(name: &str) -> Result<String, StapleProblem> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty()
        || name.chars().count() > MAX_STAPLE_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(StapleProblem);
    }
    Ok(name)
}

/// What names are compared by: case and extra white space are ignored, and
/// nothing else, so "salt" is "Salt " but not "sea salt".
pub fn staple_key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The staples a new pantry starts with, in `language` (English when unknown).
pub fn default_staples(language: Option<&str>) -> &'static [&'static str] {
    match language.unwrap_or("en") {
        "de" => &[
            "Salz",
            "Pfeffer",
            "Schwarzer Pfeffer",
            "Olivenöl",
            "Pflanzenöl",
            "Sonnenblumenöl",
            "Wasser",
        ],
        "es" => &[
            "Sal",
            "Pimienta",
            "Pimienta negra",
            "Aceite de oliva",
            "Aceite vegetal",
            "Aceite de girasol",
            "Agua",
        ],
        "fr" => &[
            "Sel",
            "Poivre",
            "Poivre noir",
            "Huile d'olive",
            "Huile végétale",
            "Huile de tournesol",
            "Eau",
        ],
        "it" => &[
            "Sale",
            "Pepe",
            "Pepe nero",
            "Olio d'oliva",
            "Olio vegetale",
            "Olio di girasole",
            "Acqua",
        ],
        _ => &[
            "Salt",
            "Pepper",
            "Black pepper",
            "Olive oil",
            "Vegetable oil",
            "Sunflower oil",
            "Water",
        ],
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Staple {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PantryResponse {
    pub staples: Vec<Staple>,
}

/// Query of `GET /api/pantry`: a household's pantry, or the caller's own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PantryQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub household: Option<u64>,
    /// `en`, `de`, `es`, `fr` or `it`: the language of the default staples a
    /// new pantry starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl PantryQuery {
    pub fn space(&self) -> TaskSpace {
        self.household
            .map_or(TaskSpace::Personal, TaskSpace::Household)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddStaple {
    pub space: TaskSpace,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetPantry {
    pub space: TaskSpace,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}
