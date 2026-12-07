//! Import jobs (#26): a person asks for an import and polls the job; a worker
//! tick of the server runs the jobs. The jobs live in Postgres, so the ones
//! that were waiting or running when the server stopped run on.

use std::time::Duration;

use super::{HouseholdService, Result, ServiceError};
use crate::import::{self, ai, fetch, receipt, video};
use crate::protocol::ai::AiJob;
use crate::protocol::import::{
    CreateImport, ImportDraft, ImportFailure, ImportJob, ImportKind, ImportStep, MAX_IMAGE_BYTES,
    MAX_TEXT_CHARS, MAX_URL_CHARS, PhotoQuery, image_type,
};
use crate::protocol::money::{CreateReceiptRead, Receipt};
use crate::repositories::ClaimedImport;

/// Jobs one person may have waiting or running.
const MAX_OPEN_PER_PERSON: u64 = 5;
/// Jobs one tick of the worker runs at most, so that a tick ends.
const MAX_PER_TICK: usize = 10;
/// The longest a single job may run.
const JOB_TIME: Duration = Duration::from_secs(150);
/// A video is downloaded, read and transcribed first.
const VIDEO_JOB_TIME: Duration = Duration::from_secs(300);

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
        let (kind, input) = match request {
            CreateImport::RecipeUrl { url, language } => {
                if url.chars().count() > MAX_URL_CHARS {
                    return Err(ServiceError::InvalidImportUrl);
                }
                let url = fetch::parse_url(&url)
                    .map_err(|_| ServiceError::InvalidImportUrl)?
                    .to_string();
                (
                    ImportKind::RecipeUrl,
                    CreateImport::RecipeUrl {
                        url,
                        language: tidy_language(language),
                    },
                )
            }
            CreateImport::RecipeVideo { url, language } => {
                if url.chars().count() > MAX_URL_CHARS {
                    return Err(ServiceError::InvalidImportUrl);
                }
                let url = video::check_link(&url).map_err(|failure| match failure {
                    ImportFailure::UnsupportedVideo => ServiceError::UnsupportedVideo,
                    _ => ServiceError::InvalidImportUrl,
                })?;
                (
                    ImportKind::RecipeVideo,
                    CreateImport::RecipeVideo {
                        url,
                        language: tidy_language(language),
                    },
                )
            }
            CreateImport::RecipeText { text, language } => {
                // Refused here, before a job exists (#27).
                if text.chars().count() > MAX_TEXT_CHARS {
                    return Err(ServiceError::ImportTextTooLong);
                }
                let text = text.trim().to_owned();
                if text.is_empty() {
                    return Err(ServiceError::BadRequest);
                }
                (
                    ImportKind::RecipeText,
                    CreateImport::RecipeText {
                        text,
                        language: tidy_language(language),
                    },
                )
            }
        };
        if self.store.open_imports(user.id).await? >= MAX_OPEN_PER_PERSON {
            return Err(ServiceError::RateLimited);
        }
        let input = serde_json::to_string(&input).map_err(|_| ServiceError::Internal)?;
        Ok(self
            .store
            .create_import(user.id, kind, &input, None)
            .await?)
    }

    /// Queues the reading of a photo (#27). The type is decided by the bytes,
    /// not by what the client says; the photo waits in the job and is cleared
    /// when the job ends.
    pub async fn create_photo_import(
        &self,
        token: &str,
        query: PhotoQuery,
        bytes: &[u8],
    ) -> Result<ImportJob> {
        let user = self.authenticate(token).await?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(ServiceError::FileTooLarge);
        }
        if image_type(bytes).is_none() {
            return Err(ServiceError::FileTypeNotAllowed);
        }
        if self.store.open_imports(user.id).await? >= MAX_OPEN_PER_PERSON {
            return Err(ServiceError::RateLimited);
        }
        let input = serde_json::json!({"language": tidy_language(query.language)}).to_string();
        Ok(self
            .store
            .create_import(user.id, ImportKind::RecipePhoto, &input, Some(bytes))
            .await?)
    }

    /// Saves the receipt of a photo and queues the reading of it (#35). The
    /// receipt exists at once, empty and marked as being read; the job fills it
    /// in or marks it failed, and a person checks it before it is anything
    /// more. The same key again returns the same receipt and queues nothing.
    pub async fn create_receipt_read(
        &self,
        token: &str,
        request: CreateReceiptRead,
    ) -> Result<Receipt> {
        let user = self.authenticate(token).await?;
        if self.store.open_imports(user.id).await? >= MAX_OPEN_PER_PERSON {
            return Err(ServiceError::RateLimited);
        }
        let (created, new) = self.store.create_receipt_read(user.id, &request).await?;
        if new {
            let input = serde_json::json!({
                "receipt": created.id,
                "language": tidy_language(request.language),
            })
            .to_string();
            self.store
                .create_import(user.id, ImportKind::ReceiptPhoto, &input, None)
                .await?;
        }
        Ok(created)
    }

    /// Reads a receipt's photo and writes what could be read into the receipt.
    /// Whatever goes wrong with the AI ends as a failed receipt, never as a
    /// job that goes on: the receipt can be typed in.
    async fn run_receipt_read(&self, claimed: ClaimedImport) -> Result<()> {
        let input: serde_json::Value = serde_json::from_str(&claimed.input).unwrap_or_default();
        let id = input["receipt"].as_u64().unwrap_or_default();
        let language = tidy_language(input["language"].as_str().map(str::to_owned));
        let read = match tokio::time::timeout(JOB_TIME, self.receipt_read(id, language.as_deref()))
            .await
        {
            Ok(read) => read?,
            Err(_) => None,
        };
        self.store.finish_receipt_read(id, read.as_ref()).await?;
        self.store.complete_import(claimed.id).await?;
        Ok(())
    }

    /// What the AI read, or nothing. The outer error is the server's own trouble.
    async fn receipt_read(
        &self,
        id: u64,
        language: Option<&str>,
    ) -> Result<Option<crate::protocol::money::ReceiptFields>> {
        // A receipt that is not waiting any more (changed by a person, or deleted) is left alone.
        let Some(waiting) = self.store.receipt_to_read(id).await? else {
            return Ok(None);
        };
        let Some(ai_config) = self.ai_for(AiJob::Vision).await? else {
            return Ok(None);
        };
        let Some(photo) = waiting.photo else {
            return Ok(None);
        };
        let Ok((_, key)) = self.store.document_file(waiting.owner, photo).await else {
            return Ok(None);
        };
        let Ok(bytes) = tokio::fs::read(self.file_path(key)).await else {
            return Ok(None);
        };
        let media_type = match image_type(&bytes) {
            Some(media_type) if bytes.len() <= MAX_IMAGE_BYTES => media_type,
            _ => return Ok(None),
        };
        let categories = self.store.categories_of_receipt(id).await?;
        let read = receipt::read(
            &ai_config,
            media_type,
            &bytes,
            &categories,
            language,
            &receipt::today(),
        )
        .await;
        Ok(match read {
            Ok(mut fields) => {
                fields.photo = Some(photo);
                Some(fields)
            }
            Err(failure) => {
                tracing::info!(receipt = id, %failure, "a receipt could not be read");
                None
            }
        })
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
        // A receipt that waits for a job that is gone is not left waiting.
        self.store.fail_unread_receipts().await?;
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
        if claimed.kind == ImportKind::ReceiptPhoto {
            return self.run_receipt_read(claimed).await;
        }
        let outcome = match tokio::time::timeout(
            if claimed.kind == ImportKind::RecipeVideo {
                VIDEO_JOB_TIME
            } else {
                JOB_TIME
            },
            self.import_outcome(&claimed),
        )
        .await
        {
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
        match claimed.kind {
            ImportKind::RecipeUrl => self.url_outcome(claimed).await,
            ImportKind::RecipeVideo => self.video_outcome(claimed).await,
            // Receipts are read by `run_receipt_read`, which never gets here.
            ImportKind::ReceiptPhoto => Ok(Err(ImportFailure::InvalidUrl)),
            ImportKind::RecipeText | ImportKind::RecipePhoto => self.source_outcome(claimed).await,
        }
    }

    /// A pasted text or a photo, read by the AI the admin set up (#27). The
    /// recipe has no source link; nothing is made up to fill one.
    async fn source_outcome(
        &self,
        claimed: &ClaimedImport,
    ) -> Result<std::result::Result<ImportDraft, ImportFailure>> {
        let photo = claimed.kind == ImportKind::RecipePhoto;
        let (text, language) = match serde_json::from_str::<CreateImport>(&claimed.input) {
            Ok(CreateImport::RecipeText { text, language }) => (Some(text), language),
            _ => (
                None,
                serde_json::from_str::<serde_json::Value>(&claimed.input)
                    .ok()
                    .and_then(|v| v["language"].as_str().map(str::to_owned)),
            ),
        };
        let job = if photo { AiJob::Vision } else { AiJob::Parsing };
        let Some(ai_config) = self.ai_for(job).await? else {
            return Ok(Err(import::NO_AI));
        };
        let source = match (&text, &claimed.payload) {
            (Some(text), _) if !photo => ai::Source::Text(text),
            (_, Some(bytes)) if photo => match image_type(bytes) {
                Some(media_type) => ai::Source::Photo { bytes, media_type },
                None => return Ok(Err(ImportFailure::NothingReadable)),
            },
            _ => return Ok(Err(ImportFailure::InvalidUrl)),
        };
        self.store
            .set_import_step(claimed.id, ImportStep::AskingAi)
            .await?;
        Ok(ai::read_source(&ai_config, source, language.as_deref())
            .await
            .map(|recipe| import::from_ai(import::without_source(recipe))))
    }

    /// A short video (#28): the caption, the sound and a few frames go to the
    /// AIs the admin set up. Without a transcription AI the sound is not used;
    /// without a vision AI the frames are not. The recipe links to the video.
    async fn video_outcome(
        &self,
        claimed: &ClaimedImport,
    ) -> Result<std::result::Result<ImportDraft, ImportFailure>> {
        let Ok(CreateImport::RecipeVideo { url, language }) =
            serde_json::from_str::<CreateImport>(&claimed.input)
        else {
            return Ok(Err(ImportFailure::InvalidUrl));
        };
        let (vision, parsing, transcription) = (
            self.ai_for(AiJob::Vision).await?,
            self.ai_for(AiJob::Parsing).await?,
            self.ai_for(AiJob::Transcription).await?,
        );
        if vision.is_none() && parsing.is_none() {
            return Ok(Err(import::NO_AI));
        }
        self.store
            .set_import_step(claimed.id, ImportStep::Downloading)
            .await?;
        let loaded = match video::load(&self.config.video_tools, &url).await {
            Ok(loaded) => loaded,
            Err(failure) => return Ok(Err(failure)),
        };

        let mut text = String::new();
        if !loaded.caption.is_empty() {
            text.push_str(&format!("Caption:\n{}\n\n", loaded.caption));
        }
        if let (Some(ai_config), Some(audio)) = (&transcription, &loaded.audio) {
            self.store
                .set_import_step(claimed.id, ImportStep::Transcribing)
                .await?;
            match ai::transcribe(ai_config, ai_config.openrouter, audio, language.as_deref()).await
            {
                Ok(spoken) if !spoken.is_empty() => {
                    text.push_str(&format!("Spoken words:\n{spoken}\n"));
                }
                // The caption may be enough; a failed transcription is not the end.
                Ok(_) => {}
                Err(failure) => tracing::info!(job = claimed.id, %failure, "transcription failed"),
            }
        }
        let frames = if vision.is_some() {
            loaded.frames
        } else {
            Vec::new()
        };
        if text.trim().is_empty() && frames.is_empty() {
            return Ok(Err(ImportFailure::NothingReadable));
        }

        self.store
            .set_import_step(claimed.id, ImportStep::AskingAi)
            .await?;
        // Frames go to the vision AI; text alone goes to the parsing one.
        let first = if frames.is_empty() {
            parsing.as_ref().or(vision.as_ref())
        } else {
            vision.as_ref()
        };
        let Some(ai_config) = first else {
            return Ok(Err(import::NO_AI));
        };
        let mut answered = ai::read_source(
            ai_config,
            ai::Source::Video {
                text: &text,
                frames: &frames,
            },
            language.as_deref(),
        )
        .await;
        // A model that cannot read images may still read the words.
        if answered == Err(ImportFailure::ImagesNotSupported)
            && !text.trim().is_empty()
            && let Some(ai_config) = parsing.as_ref()
        {
            answered =
                ai::read_source(ai_config, ai::Source::Text(&text), language.as_deref()).await;
        }
        Ok(answered.map(|recipe| import::from_ai(import::finish(recipe, &url))))
    }

    async fn url_outcome(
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
