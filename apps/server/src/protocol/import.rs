//! Imports: a background job turns a source, so far a web link, into a draft
//! recipe that the person reviews before anything is saved (#26).
//!
//! A job belongs to whoever created it; anyone else gets the answer for a job
//! that does not exist. The job survives a restart of the server. The draft is
//! never a recipe: saving it is the ordinary create of a recipe, after review.

use serde::{Deserialize, Serialize};

use crate::protocol::recipe::RecipeFields;

pub const IMPORTS_PATH: &str = "/api/imports";

pub fn import_path(job: u64) -> String {
    format!("{IMPORTS_PATH}/{job}")
}

pub const MAX_URL_CHARS: usize = 2000;

/// What to import. New sources are new variants, run by the same job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CreateImport {
    /// A recipe on a web page.
    RecipeUrl {
        url: String,
        /// The language the recipe is written in when an AI is needed, such
        /// as `de`. Without one the page's own language is kept.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        language: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportKind {
    RecipeUrl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportStatus {
    Queued,
    Running,
    Done,
    Failed,
}

/// Where a running job is, for a progress display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportStep {
    Queued,
    Fetching,
    Reading,
    AskingAi,
    Done,
}

/// Why a job failed. Texts are in the app's catalogs under `import-failure-<code>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum ImportFailure {
    #[error("that is not a web address")]
    InvalidUrl,
    /// A local or private network address, also reached by a redirect.
    #[error("the address is on a private or local network")]
    AddressNotAllowed,
    #[error("the page could not be loaded")]
    FetchFailed,
    /// The site refused the server (401, 403 or 429), as many sites do for
    /// automated visits.
    #[error("the site refused to give the page to the server")]
    Blocked,
    #[error("the page is too large")]
    TooLarge,
    #[error("the page took too long")]
    TimedOut,
    #[error("the address is not a web page")]
    NotAPage,
    /// The page has no usable recipe and no AI is set up to read it.
    #[error("no recipe data on the page, and no AI is set up")]
    AiNotSetUp,
    #[error("the AI could not read a recipe from the page")]
    NoRecipe,
    #[error("the AI did not answer")]
    AiFailed,
    /// The server stopped again and again while it ran the job.
    #[error("the job was interrupted")]
    Interrupted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportDraft {
    /// The recipe to review. Its `nutrition.estimated` says whether an AI made
    /// the nutrition values up.
    pub recipe: RecipeFields,
    /// Whether an AI wrote any of it. Without one it is the page's own data.
    pub ai_used: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportJob {
    pub id: u64,
    pub kind: ImportKind,
    pub status: ImportStatus,
    pub step: ImportStep,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<ImportFailure>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<ImportDraft>,
}
