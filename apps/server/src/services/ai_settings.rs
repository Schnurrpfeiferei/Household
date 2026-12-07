//! The AI the admin sets up for imports (#26). The choices are ordinary server
//! settings; each job's key is a secret setting (#44). Admin only.

use std::collections::BTreeMap;

use super::{HouseholdService, Result, ServiceError};
use crate::import::ai::Ai;
use crate::protocol::ai::{
    AiJob, AiJobSettings, AiJobState, AiProvider, AiSettingsResponse, presets,
};
use crate::protocol::secret::SecretStatus;

const SETTING: &str = "ai";

impl HouseholdService {
    async fn stored_ai(&self) -> Result<BTreeMap<String, AiJobSettings>> {
        Ok(match self.store.server_setting(SETTING).await? {
            // A value that cannot be read counts as no AI, never as an error.
            Some(json) => serde_json::from_str(&json).unwrap_or_default(),
            None => BTreeMap::new(),
        })
    }

    async fn ai_job_state(
        &self,
        job: AiJob,
        stored: &BTreeMap<String, AiJobSettings>,
    ) -> Result<AiJobState> {
        let settings = stored.get(job.name()).cloned().unwrap_or_default();
        let key = self.secret_state(job.secret_name()).await?.status;
        let (url, model) = settings.effective(job);
        let ready = settings.provider != AiProvider::None
            && url.is_some()
            && model.is_some()
            && (!settings.provider.needs_key() || key == SecretStatus::Set);
        Ok(AiJobState {
            job,
            settings,
            key,
            ready,
        })
    }

    /// The AI settings of every job. Admin only; anyone else gets
    /// [`ServiceError::NotFound`].
    pub async fn ai_settings(&self, token: &str) -> Result<AiSettingsResponse> {
        self.require_admin(token).await?;
        let stored = self.stored_ai().await?;
        let mut jobs = Vec::new();
        for job in AiJob::ALL {
            jobs.push(self.ai_job_state(job, &stored).await?);
        }
        Ok(AiSettingsResponse {
            key_configured: self.secrets.is_some(),
            presets: presets(),
            jobs,
        })
    }

    /// Replaces the settings of one job. Admin only. The key is set through
    /// the secrets path, not here.
    pub async fn update_ai_job(
        &self,
        token: &str,
        job: &str,
        mut settings: AiJobSettings,
    ) -> Result<AiJobState> {
        self.require_admin(token).await?;
        let job = AiJob::parse(job).ok_or(ServiceError::NotFound)?;
        settings.tidy()?;
        let mut stored = self.stored_ai().await?;
        if settings == AiJobSettings::default() {
            stored.remove(job.name());
        } else {
            stored.insert(job.name().to_owned(), settings);
        }
        let json = serde_json::to_string(&stored).map_err(|_| ServiceError::Internal)?;
        self.store.set_server_setting(SETTING, &json).await?;
        self.ai_job_state(job, &stored).await
    }

    /// What a job asks with, or `None` when it is not set up: no provider, no
    /// address or model, or a provider that needs a key it does not have.
    /// Read on every use, so a change works at once.
    pub(super) async fn ai_for(&self, job: AiJob) -> Result<Option<Ai>> {
        let stored = self.stored_ai().await?;
        let settings = stored.get(job.name()).cloned().unwrap_or_default();
        if settings.provider == AiProvider::None {
            return Ok(None);
        }
        let (Some(base_url), Some(model)) = settings.effective(job) else {
            return Ok(None);
        };
        let key = self.secret(job.secret_name()).await?;
        if settings.provider.needs_key() && key.is_none() {
            return Ok(None);
        }
        Ok(Some(Ai {
            base_url,
            model,
            key,
            openrouter: settings.provider == AiProvider::Openrouter,
        }))
    }
}
