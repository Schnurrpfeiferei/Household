//! Recipes: title, ingredients and steps in optional named sections, tags from
//! one fixed list, units from another. A recipe is personal (only its owner
//! sees it) or belongs to a household (every member sees and changes it).
//! Something the caller may not see is answered like something that does not
//! exist.
//!
//! Like items, the server assigns every id and a create carries a random key
//! that only makes a retry safe. A deleted recipe stays as an empty record
//! marked `deleted`, so that a device that was offline learns of it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::task::TaskSpace;

pub const RECIPES_PATH: &str = "/api/recipes";

pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_DESCRIPTION_CHARS: usize = 2000;
pub const MAX_SOURCE_CHARS: usize = 500;
pub const MAX_SERVINGS: u32 = 1000;
pub const MAX_MINUTES: u32 = 10_000;
pub const MAX_GROUPS: usize = 20;
pub const MAX_ROWS: usize = 200;
pub const MAX_GROUP_NAME_CHARS: usize = 100;
pub const MAX_INGREDIENT_CHARS: usize = 200;
pub const MAX_STEP_CHARS: usize = 2000;
pub const MAX_AMOUNT: f64 = 1_000_000.0;
pub const MAX_NUTRITION: f64 = 100_000.0;

pub fn recipe_path(recipe: u64) -> String {
    format!("{RECIPES_PATH}/{recipe}")
}

/// Tells the server a recipe was cooked (cook mode finished), for quests.
/// No body; the answer is empty. Cooking the same recipe twice a day counts once.
pub fn recipe_cooked_path(recipe: u64) -> String {
    format!("{RECIPES_PATH}/{recipe}/cooked")
}

/// Units, in groups: mass, volume, spoons and counts. Texts for them are in
/// the app's catalogs under `unit-<key>`.
pub const UNITS: &[&str] = &[
    "g", "kg", "oz", "lb", // mass
    "ml", "l", "fl_oz", "cup", // volume
    "tsp", "tbsp", // spoons
    "piece", "pinch", "clove", "slice", "can", "pack", "bunch", // counts
];

/// Tags, by group. Texts are under `tag-<key>`.
pub const CUISINE_TAGS: &[&str] = &[
    "italian",
    "french",
    "german",
    "spanish",
    "asian",
    "mexican",
    "american",
    "mediterranean",
    "indian",
];
pub const DISH_TAGS: &[&str] = &[
    "starter", "main", "side", "soup", "salad", "dessert", "baking", "drink", "sauce",
];
pub const DIET_TAGS: &[&str] = &[
    "vegetarian",
    "vegan",
    "gluten_free",
    "dairy_free",
    "nut_free",
];
pub const NUTRITION_TAGS: &[&str] = &["high_protein", "low_carb", "low_fat", "low_sugar"];
pub const TIME_TAGS: &[&str] = &["under_15", "under_30", "under_60", "slow"];
/// A recipe has at most one of these.
pub const MEAL_TAGS: &[&str] = &["breakfast", "midday", "afternoon", "snack"];

/// Every tag with its group name, in the order they are offered.
pub fn all_tags() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        ("cuisine", CUISINE_TAGS),
        ("dish", DISH_TAGS),
        ("diet", DIET_TAGS),
        ("nutrition", NUTRITION_TAGS),
        ("time", TIME_TAGS),
        ("meal", MEAL_TAGS),
    ]
    .into_iter()
    .flat_map(|(group, tags)| tags.iter().map(move |tag| (group, *tag)))
}

/// Why a recipe is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RecipeProblem {
    #[error("the recipe needs a title of 1 to 200 characters")]
    Title,
    #[error("a text of the recipe is too long, or has a character that is not allowed")]
    TooLong,
    #[error("servings and minutes must be whole numbers within range")]
    Number,
    #[error("an amount must be a number above 0")]
    Amount,
    #[error("that unit is not in the list")]
    Unit,
    #[error("that tag is not in the list, or the recipe has more than one meal tag")]
    Tag,
    #[error("the recipe has too many sections or rows")]
    TooMany,
    #[error("a nutrition value must be a number from 0")]
    Nutrition,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ingredient {
    pub name: String,
    /// Absent when unknown: nothing is guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// One of [`UNITS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A named part of the ingredients, such as "Dough". A recipe without
/// sections has one group without a name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IngredientGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub ingredients: Vec<Ingredient>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub steps: Vec<String>,
}

/// Per serving. Every value is optional.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Nutrition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calories: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protein: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carbs: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fat: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiber: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sugar: Option<f64>,
    /// An AI made the values up from the ingredients; the recipe did not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub estimated: bool,
}

impl Nutrition {
    fn values(&self) -> [Option<f64>; 6] {
        [
            self.calories,
            self.protein,
            self.carbs,
            self.fat,
            self.fiber,
            self.sugar,
        ]
    }

    pub fn is_empty(&self) -> bool {
        self.values().iter().all(Option::is_none)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RecipeFields {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servings: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prep_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cook_minutes: Option<u32>,
    #[serde(default)]
    pub ingredient_groups: Vec<IngredientGroup>,
    #[serde(default)]
    pub step_groups: Vec<StepGroup>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutrition: Option<Nutrition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

fn tidy_opt(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
}

fn line_ok(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.chars().any(char::is_control)
}

/// Text that may span lines (a description or a step).
fn text_ok(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.chars().any(|c| c.is_control() && c != '\n')
}

fn tidy_group_name(name: &mut Option<String>) -> Result<(), RecipeProblem> {
    tidy_opt(name);
    match name {
        Some(name) if !line_ok(name, MAX_GROUP_NAME_CHARS) => Err(RecipeProblem::TooLong),
        _ => Ok(()),
    }
}

impl RecipeFields {
    /// Trims text, turns white space into no value, drops empty rows and
    /// checks the result. Both the client and the server run this.
    pub fn tidy(&mut self) -> Result<(), RecipeProblem> {
        self.title = self.title.trim().to_owned();
        if self.title.is_empty() || !line_ok(&self.title, MAX_TITLE_CHARS) {
            return Err(RecipeProblem::Title);
        }
        tidy_opt(&mut self.description);
        if self
            .description
            .as_deref()
            .is_some_and(|d| !text_ok(d, MAX_DESCRIPTION_CHARS))
        {
            return Err(RecipeProblem::TooLong);
        }
        tidy_opt(&mut self.source);
        if self
            .source
            .as_deref()
            .is_some_and(|s| !line_ok(s, MAX_SOURCE_CHARS))
        {
            return Err(RecipeProblem::TooLong);
        }
        if self
            .servings
            .is_some_and(|n| !(1..=MAX_SERVINGS).contains(&n))
        {
            return Err(RecipeProblem::Number);
        }
        for minutes in [self.prep_minutes, self.cook_minutes].into_iter().flatten() {
            if !(1..=MAX_MINUTES).contains(&minutes) {
                return Err(RecipeProblem::Number);
            }
        }
        if self.ingredient_groups.len() > MAX_GROUPS || self.step_groups.len() > MAX_GROUPS {
            return Err(RecipeProblem::TooMany);
        }
        let mut rows = 0;
        for group in &mut self.ingredient_groups {
            tidy_group_name(&mut group.name)?;
            group.ingredients.retain(|i| !i.name.trim().is_empty());
            rows += group.ingredients.len();
            for ingredient in &mut group.ingredients {
                ingredient.name = ingredient.name.trim().to_owned();
                tidy_opt(&mut ingredient.note);
                tidy_opt(&mut ingredient.unit);
                if !line_ok(&ingredient.name, MAX_INGREDIENT_CHARS)
                    || ingredient
                        .note
                        .as_deref()
                        .is_some_and(|n| !line_ok(n, MAX_INGREDIENT_CHARS))
                {
                    return Err(RecipeProblem::TooLong);
                }
                if ingredient
                    .amount
                    .is_some_and(|a| !a.is_finite() || a <= 0.0 || a > MAX_AMOUNT)
                {
                    return Err(RecipeProblem::Amount);
                }
                if ingredient
                    .unit
                    .as_deref()
                    .is_some_and(|u| !UNITS.contains(&u))
                {
                    return Err(RecipeProblem::Unit);
                }
            }
        }
        for group in &mut self.step_groups {
            tidy_group_name(&mut group.name)?;
            for step in &mut group.steps {
                *step = step.trim().to_owned();
            }
            group.steps.retain(|s| !s.is_empty());
            rows += group.steps.len();
            if group.steps.iter().any(|s| !text_ok(s, MAX_STEP_CHARS)) {
                return Err(RecipeProblem::TooLong);
            }
        }
        if rows > MAX_ROWS * 2
            || self
                .ingredient_groups
                .iter()
                .map(|g| g.ingredients.len())
                .sum::<usize>()
                > MAX_ROWS
        {
            return Err(RecipeProblem::TooMany);
        }
        let mut seen = Vec::new();
        for tag in &self.tags {
            if !all_tags().any(|(_, known)| known == tag) || seen.contains(&tag.as_str()) {
                return Err(RecipeProblem::Tag);
            }
            seen.push(tag.as_str());
        }
        if self
            .tags
            .iter()
            .filter(|t| MEAL_TAGS.contains(&t.as_str()))
            .count()
            > 1
        {
            return Err(RecipeProblem::Tag);
        }
        if let Some(nutrition) = &self.nutrition {
            if nutrition
                .values()
                .into_iter()
                .flatten()
                .any(|v| !v.is_finite() || !(0.0..=MAX_NUTRITION).contains(&v))
            {
                return Err(RecipeProblem::Nutrition);
            }
            if nutrition.is_empty() {
                self.nutrition = None;
            }
        }
        Ok(())
    }

    /// Minutes of preparing and cooking together, when either is known.
    pub fn total_minutes(&self) -> Option<u32> {
        match (self.prep_minutes, self.cook_minutes) {
            (None, None) => None,
            (a, b) => Some(a.unwrap_or(0) + b.unwrap_or(0)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: RecipeFields,
    /// Milliseconds since the Unix epoch, set by the server.
    pub created: u64,
    /// Removed. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateRecipe {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: RecipeFields,
}

/// Replaces every field of a recipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateRecipe {
    #[serde(flatten)]
    pub fields: RecipeFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipesResponse {
    pub recipes: Vec<Recipe>,
    pub head: u64,
}

// --- Adding the missing part with AI (#29) ---

pub const COMPLETE_PATH: &str = "/api/recipes/complete";
/// The most characters of the message that says what is missing.
pub const MAX_COMPLETE_MESSAGE_CHARS: usize = 1000;

/// Asks the AI for the part a recipe lacks. The recipe is the one being edited,
/// saved or not; nothing is saved by asking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompleteRecipe {
    pub recipe: RecipeFields,
    /// What is missing, such as "how to make the dough".
    pub message: String,
    /// The language to write in, such as `de`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// New rows only, each in the section it belongs to (a name, or none).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RecipeAddition {
    #[serde(default)]
    pub ingredient_groups: Vec<IngredientGroup>,
    #[serde(default)]
    pub step_groups: Vec<StepGroup>,
}

impl RecipeAddition {
    pub fn is_empty(&self) -> bool {
        self.ingredient_groups
            .iter()
            .all(|g| g.ingredients.is_empty())
            && self.step_groups.iter().all(|g| g.steps.is_empty())
    }
}

fn same_section(a: &Option<String>, b: &Option<String>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.trim().to_lowercase() == b.trim().to_lowercase(),
        _ => false,
    }
}

fn key(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Appends `add` to `groups` without touching a row that is there: rows go to
/// the section of the same name (or the unnamed one) and a section that does
/// not exist is added at the end. A row whose key is already in its section,
/// also one added a moment ago, is dropped. Returns the rows that were added.
fn place<G, R: Clone>(
    groups: &mut Vec<G>,
    add: Vec<G>,
    name: impl Fn(&G) -> &Option<String>,
    rows: impl Fn(&mut G) -> &mut Vec<R>,
    row_key: impl Fn(&R) -> String,
    blank: impl Fn(Option<String>) -> G,
) -> Vec<(Option<String>, Vec<R>)> {
    let mut added: Vec<(Option<String>, Vec<R>)> = Vec::new();
    for mut group in add {
        let section = name(&group).clone();
        let new_rows = std::mem::take(rows(&mut group));
        let at = match groups.iter().position(|g| same_section(name(g), &section)) {
            Some(at) => at,
            None => {
                groups.push(blank(section.clone()));
                groups.len() - 1
            }
        };
        let mut kept = Vec::new();
        for row in new_rows {
            let k = row_key(&row);
            if k.is_empty() || rows(&mut groups[at]).iter().any(|r| row_key(r) == k) {
                continue;
            }
            rows(&mut groups[at]).push(row.clone());
            kept.push(row);
        }
        if !kept.is_empty() {
            added.push((section, kept));
        }
    }
    added
}

impl RecipeFields {
    /// The recipe with `add` appended (see `place`), and what was really added.
    /// Existing rows, their order, the servings and everything else stay as
    /// they are.
    pub fn with_addition(&self, add: RecipeAddition) -> (RecipeFields, RecipeAddition) {
        let mut result = self.clone();
        let ingredients = place(
            &mut result.ingredient_groups,
            add.ingredient_groups,
            |g| &g.name,
            |g| &mut g.ingredients,
            |i| key(&i.name),
            |name| IngredientGroup {
                name,
                ingredients: Vec::new(),
            },
        );
        let steps = place(
            &mut result.step_groups,
            add.step_groups,
            |g| &g.name,
            |g| &mut g.steps,
            |s| key(s),
            |name| StepGroup {
                name,
                steps: Vec::new(),
            },
        );
        let added = RecipeAddition {
            ingredient_groups: ingredients
                .into_iter()
                .map(|(name, ingredients)| IngredientGroup { name, ingredients })
                .collect(),
            step_groups: steps
                .into_iter()
                .map(|(name, steps)| StepGroup { name, steps })
                .collect(),
        };
        (result, added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe() -> RecipeFields {
        RecipeFields {
            title: "Pizza".into(),
            servings: Some(4),
            ingredient_groups: vec![
                IngredientGroup {
                    name: Some("Topping".into()),
                    ingredients: vec![Ingredient {
                        name: "Tomatoes".into(),
                        ..Ingredient::default()
                    }],
                },
                IngredientGroup {
                    name: None,
                    ingredients: vec![Ingredient {
                        name: "Salt".into(),
                        ..Ingredient::default()
                    }],
                },
            ],
            step_groups: vec![StepGroup {
                name: None,
                steps: vec!["Bake.".into()],
            }],
            ..RecipeFields::default()
        }
    }

    fn row(name: &str) -> Ingredient {
        Ingredient {
            name: name.into(),
            amount: Some(1.0),
            ..Ingredient::default()
        }
    }

    #[test]
    fn an_addition_never_touches_what_is_there() {
        let before = recipe();
        let add = RecipeAddition {
            ingredient_groups: vec![
                IngredientGroup {
                    name: Some("topping".into()),
                    ingredients: vec![row("TOMATOES "), row("Basil")],
                },
                IngredientGroup {
                    name: Some("Dough".into()),
                    ingredients: vec![row("Flour"), row("flour")],
                },
                IngredientGroup {
                    name: None,
                    ingredients: vec![row("Oil"), row("salt")],
                },
            ],
            step_groups: vec![
                StepGroup {
                    name: Some("Dough".into()),
                    steps: vec!["Knead.".into()],
                },
                StepGroup {
                    name: None,
                    steps: vec!["bake.".into(), "Serve.".into()],
                },
            ],
        };
        let (after, added) = before.with_addition(add);
        // Every old row is where it was, with the same content.
        assert_eq!(after.servings, Some(4));
        assert_eq!(
            after.ingredient_groups[0].ingredients[0],
            before.ingredient_groups[0].ingredients[0]
        );
        assert_eq!(after.ingredient_groups[1].ingredients[0].name, "Salt");
        assert_eq!(after.step_groups[0].steps[0], "Bake.");
        // New rows are in their sections; duplicates in the same section are dropped.
        fn names(g: &IngredientGroup) -> Vec<&str> {
            g.ingredients.iter().map(|i| i.name.as_str()).collect()
        }
        assert_eq!(names(&after.ingredient_groups[0]), ["Tomatoes", "Basil"]);
        assert_eq!(names(&after.ingredient_groups[1]), ["Salt", "Oil"]);
        assert_eq!(after.ingredient_groups[2].name.as_deref(), Some("Dough"));
        assert_eq!(names(&after.ingredient_groups[2]), ["Flour"]);
        assert_eq!(after.step_groups[0].steps, ["Bake.", "Serve."]);
        assert_eq!(after.step_groups[1].steps, ["Knead."]);
        // What was added is reported, and only that.
        assert_eq!(
            added
                .ingredient_groups
                .iter()
                .map(|g| g.ingredients.len())
                .sum::<usize>(),
            3
        );
        assert_eq!(
            added
                .step_groups
                .iter()
                .map(|g| g.steps.len())
                .sum::<usize>(),
            2
        );
    }

    #[test]
    fn the_same_name_in_another_section_is_not_a_duplicate() {
        let (after, added) = recipe().with_addition(RecipeAddition {
            ingredient_groups: vec![IngredientGroup {
                name: Some("Dough".into()),
                ingredients: vec![row("Salt")],
            }],
            step_groups: Vec::new(),
        });
        assert_eq!(after.ingredient_groups[2].ingredients[0].name, "Salt");
        assert!(!added.is_empty());
        assert!(
            recipe()
                .with_addition(RecipeAddition::default())
                .1
                .is_empty()
        );
    }
}
