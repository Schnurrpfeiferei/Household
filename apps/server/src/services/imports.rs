//! Import jobs (#26): a person asks for an import and polls the job; a worker
//! tick of the server runs the jobs. The jobs live in Postgres, so the ones
//! that were waiting or running when the server stopped run on.

use std::time::Duration;

use super::{HouseholdService, Result, ServiceError};
use crate::import::{self, ai, fetch};
use crate::protocol::ai::AiJob;
use crate::protocol::import::{
    CreateImport, ImportDraft, ImportFailure, ImportJob, ImportKind, ImportStep, MAX_URL_CHARS,
};
use crate::repositories::ClaimedImport;

/// Jobs one person may have waiting or running.
const MAX_OPEN_PER_PERSON: u64 = 5;
/// Jobs one tick of the worker runs at most, so that a tick ends.
const MAX_PER_TICK: usize = 10;
/// The longest a single job may run.
const JOB_TIME: Duration = Duration::from_secs(150);

/// A language code such as `de` or `pt-BR`, or nothing.
fn tidy_language(language: Option<String>) -> Option<String> {
    language.map(|l| l.trim().to_owned()).filter(|l| {
        (2..=12).contains(&l.len()) && l.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
    })
}

impl HouseholdService {
    /// Queues an import for the caller. The address is checked here for its
    /// shape; whether it may be reached is checked when the page is loaded,
    /// for the address and for every redirect.
    pub async fn create_import(&self, token: &str, request: CreateImport) -> Result<ImportJob> {
        let user = self.authenticate(token).await?;
        let CreateImport::RecipeUrl { url, language } = request;
        if url.chars().count() > MAX_URL_CHARS {
            return Err(ServiceError::InvalidImportUrl);
        }
        let url = fetch::parse_url(&url)
            .map_err(|_| ServiceError::InvalidImportUrl)?
            .to_string();
        if self.store.open_imports(user.id).await? >= MAX_OPEN_PER_PERSON {
            return Err(ServiceError::RateLimited);
        }
        let input = serde_json::to_string(&CreateImport::RecipeUrl {
            url,
            language: tidy_language(language),
        })
        .map_err(|_| ServiceError::Internal)?;
        Ok(self
            .store
            .create_import(user.id, ImportKind::RecipeUrl, &input)
            .await?)
    }

    /// The caller's job, to poll. Someone else's job does not exist.
    pub async fn import_job(&self, token: &str, id: u64) -> Result<ImportJob> {
        let user = self.authenticate(token).await?;
        Ok(self.store.import_job(user.id, id).await?)
    }

    /// Runs the waiting jobs, one after the other. The server calls this every
    /// few seconds; it returns how many jobs it ran.
    pub async fn run_imports(&self) -> Result<usize> {
        self.store.purge_imports().await?;
        let mut ran = 0;
        while ran < MAX_PER_TICK {
            let Some(claimed) = self.store.claim_import().await? else {
                break;
            };
            self.run_import(claimed).await?;
            ran += 1;
        }
        Ok(ran)
    }

    async fn run_import(&self, claimed: ClaimedImport) -> Result<()> {
        let outcome = match tokio::time::timeout(JOB_TIME, self.import_outcome(&claimed)).await {
            Ok(outcome) => outcome?,
            Err(_) => Err(ImportFailure::TimedOut),
        };
        if let Err(failure) = &outcome {
            tracing::info!(job = claimed.id, %failure, "an import failed");
        }
        self.store.finish_import(claimed.id, &outcome).await?;
        Ok(())
    }

    /// The draft or the reason there is none. The outer error is the server's
    /// own trouble, which leaves the job to be run again.
    async fn import_outcome(
        &self,
        claimed: &ClaimedImport,
    ) -> Result<std::result::Result<ImportDraft, ImportFailure>> {
        let Ok(CreateImport::RecipeUrl { url, language }) =
            serde_json::from_str::<CreateImport>(&claimed.input)
        else {
            return Ok(Err(ImportFailure::InvalidUrl));
        };
        self.store
            .set_import_step(claimed.id, ImportStep::Fetching)
            .await?;
        let reach = fetch::Reach {
            allow_loopback: self.config.import_allow_loopback,
        };
        let page = match fetch::fetch_page(&url, reach).await {
            Ok(page) => page,
            Err(failure) => return Ok(Err(failure)),
        };

        self.store
            .set_import_step(claimed.id, ImportStep::Reading)
            .await?;
        let reading = import::read(&page.html);
        if let Some(found) = &reading.structured
            && found.complete
        {
            return Ok(Ok(import::from_page(found.recipe.clone(), &page.url)));
        }

        // The page's own data is missing or incomplete: an AI has to read it.
        let Some(ai_config) = self.ai_for(AiJob::Parsing).await? else {
            return Ok(Err(import::NO_AI));
        };
        if reading.text.trim().is_empty() {
            return Ok(Err(ImportFailure::NoRecipe));
        }
        self.store
            .set_import_step(claimed.id, ImportStep::AskingAi)
            .await?;
        let known = reading.structured.map(|found| found.recipe);
        let answered = ai::read_page(
            &ai_config,
            &page.url,
            &reading.text,
            known.as_ref(),
            language.as_deref(),
        )
        .await;
        Ok(answered.map(|recipe| import::from_ai(import::merge(known, recipe, &page.url))))
    }
}
