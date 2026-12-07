//! Importing a recipe from a web page (#26): load the page safely, use its
//! schema.org data when that is complete, and otherwise ask the AI the admin
//! set up. Nothing here saves a recipe; the result is a draft to review.

pub mod ai;
pub mod fetch;
pub mod html;
pub mod receipt;
pub mod schema;
pub mod video;

use crate::protocol::import::{ImportDraft, ImportFailure};
use crate::protocol::recipe::{MAX_SOURCE_CHARS, RecipeFields};

/// What a page holds, before any AI.
pub struct Reading {
    /// The recipe in the page's own data, complete or not.
    pub structured: Option<schema::Extracted>,
    /// The page's text, for the AI.
    pub text: String,
}

pub fn read(html: &str) -> Reading {
    Reading {
        structured: schema::extract(&html::json_ld_blocks(html)),
        text: html::clip(&html::to_text(html), ai::MAX_PAGE_CHARS),
    }
}

/// Puts the page's own data and the AI's answer together. The page's data
/// wins wherever it says something; the AI fills only what is missing, and
/// nutrition it made up is marked as an estimate.
pub fn merge(structured: Option<RecipeFields>, ai: RecipeFields, url: &str) -> RecipeFields {
    let Some(page) = structured else {
        return finish(
            RecipeFields {
                nutrition: ai.nutrition.map(estimated),
                ..ai
            },
            url,
        );
    };
    let (has_ingredients, has_steps) = (schema::has_ingredients(&page), schema::has_steps(&page));
    let ingredients = if has_ingredients {
        page.ingredient_groups
    } else {
        ai.ingredient_groups
    };
    let steps = if has_steps {
        page.step_groups
    } else {
        ai.step_groups
    };
    let tags = schema::tidy_tags(page.tags.into_iter().chain(ai.tags).collect());
    finish(
        RecipeFields {
            title: if page.title.trim().is_empty() {
                ai.title
            } else {
                page.title
            },
            description: page.description.or(ai.description),
            servings: page.servings.or(ai.servings),
            prep_minutes: page.prep_minutes.or(ai.prep_minutes),
            cook_minutes: page.cook_minutes.or(ai.cook_minutes),
            ingredient_groups: ingredients,
            step_groups: steps,
            tags,
            nutrition: page.nutrition.or_else(|| ai.nutrition.map(estimated)),
            source: None,
        },
        url,
    )
}

fn estimated(
    mut nutrition: crate::protocol::recipe::Nutrition,
) -> crate::protocol::recipe::Nutrition {
    nutrition.estimated = true;
    nutrition
}

/// Sets the source and checks the recipe like any other.
pub fn finish(mut recipe: RecipeFields, url: &str) -> RecipeFields {
    recipe.source = Some(url.chars().take(MAX_SOURCE_CHARS).collect());
    // A draft the checks refuse is shown anyway: the review screen is where it
    // gets fixed, and the save runs the same checks again.
    let mut checked = recipe.clone();
    if checked.tidy().is_ok() {
        checked
    } else {
        recipe
    }
}

/// An AI-read recipe from a text or a photo: nothing to link to, and the
/// recipe is checked like any other. A refused draft is shown anyway; the
/// review screen is where it gets fixed.
pub fn without_source(recipe: RecipeFields) -> RecipeFields {
    let mut checked = recipe.clone();
    if checked.tidy().is_ok() {
        checked
    } else {
        recipe
    }
}

/// The draft for a page whose own data is complete.
pub fn from_page(recipe: RecipeFields, url: &str) -> ImportDraft {
    ImportDraft {
        recipe: finish(recipe, url),
        ai_used: false,
    }
}

pub fn from_ai(merged: RecipeFields) -> ImportDraft {
    ImportDraft {
        recipe: merged,
        ai_used: true,
    }
}

/// Why no AI can be asked, as the failure to show.
pub const NO_AI: ImportFailure = ImportFailure::AiNotSetUp;
