//! The AI the server uses for imports, set by the admin (#26).
//!
//! Each job (parsing text into a recipe, reading images, transcribing speech)
//! has its own provider, base URL, model and key. The provider is a choice
//! from a list that can grow; a provider fills in defaults and nothing more,
//! so every value stays the admin's to change. The key is a secret setting
//! (#44): it is written through the secrets path and never read back. Only the
//! admin may use these paths; everyone else gets the answer for a path that
//! does not exist.

use serde::{Deserialize, Serialize};

use crate::protocol::secret::SecretStatus;

/// Admin only: the AI settings of every job.
pub const AI_PATH: &str = "/api/admin/ai";

pub const MAX_BASE_URL_CHARS: usize = 500;
pub const MAX_MODEL_CHARS: usize = 200;

/// What the server uses an AI for. Only parsing is used so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiJob {
    Parsing,
    Vision,
    Transcription,
}

impl AiJob {
    pub const ALL: [Self; 3] = [Self::Parsing, Self::Vision, Self::Transcription];

    pub fn name(self) -> &'static str {
        match self {
            Self::Parsing => "parsing",
            Self::Vision => "vision",
            Self::Transcription => "transcription",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|job| job.name() == name)
    }

    /// The name of the secret that holds the job's API key.
    pub fn secret_name(self) -> &'static str {
        match self {
            Self::Parsing => "ai_key_parsing",
            Self::Vision => "ai_key_vision",
            Self::Transcription => "ai_key_transcription",
        }
    }
}

/// Where a job's requests go. Every provider speaks the OpenAI chat API, so a
/// new one is a new preset, not a new protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    /// No AI. The default.
    #[default]
    None,
    /// OpenRouter. Fills in its address and a model.
    Openrouter,
    /// Any server with an OpenAI compatible API, such as LiteLLM, Ollama or
    /// vLLM. Nothing is filled in; the key is optional.
    Custom,
}

impl AiProvider {
    pub const ALL: [Self; 3] = [Self::None, Self::Openrouter, Self::Custom];

    /// The address a provider fills in.
    pub fn default_base_url(self) -> Option<&'static str> {
        match self {
            Self::Openrouter => Some("https://openrouter.ai/api/v1"),
            Self::None | Self::Custom => None,
        }
    }

    /// The model a provider fills in for a job.
    pub fn default_model(self, job: AiJob) -> Option<&'static str> {
        match (self, job) {
            (Self::Openrouter, AiJob::Parsing | AiJob::Vision) => Some("openai/gpt-4o-mini"),
            (Self::Openrouter, AiJob::Transcription) => Some("openai/whisper-1"),
            _ => None,
        }
    }

    /// Whether the provider cannot work without a key.
    pub fn needs_key(self) -> bool {
        matches!(self, Self::Openrouter)
    }
}

/// What the admin chooses for one job. Empty values mean the provider's default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiJobSettings {
    #[serde(default)]
    pub provider: AiProvider,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// Why settings are refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AiSettingsProblem {
    #[error("the address must be an http or https address without a user name or password")]
    BaseUrl,
    #[error("the model name is too long, or has a character that is not allowed")]
    Model,
}

fn tidy_opt(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
}

impl AiJobSettings {
    /// Trims the values and checks them. With no provider nothing else is kept.
    pub fn tidy(&mut self) -> Result<(), AiSettingsProblem> {
        if self.provider == AiProvider::None {
            self.base_url = None;
            self.model = None;
            return Ok(());
        }
        tidy_opt(&mut self.base_url);
        tidy_opt(&mut self.model);
        if let Some(url) = &mut self.base_url {
            while url.ends_with('/') {
                url.pop();
            }
            let rest = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://"));
            let host_part = rest.map(|r| r.split(['/', '?', '#']).next().unwrap_or(""));
            let valid = url.chars().count() <= MAX_BASE_URL_CHARS
                && !url.chars().any(|c| c.is_whitespace() || c.is_control())
                && host_part.is_some_and(|h| !h.is_empty() && !h.contains('@'))
                && !url.contains(['?', '#']);
            if !valid {
                return Err(AiSettingsProblem::BaseUrl);
            }
        }
        if self
            .model
            .as_deref()
            .is_some_and(|m| m.chars().count() > MAX_MODEL_CHARS || m.chars().any(char::is_control))
        {
            return Err(AiSettingsProblem::Model);
        }
        Ok(())
    }

    /// The address and model a request uses: the admin's, else the provider's.
    pub fn effective(&self, job: AiJob) -> (Option<String>, Option<String>) {
        (
            self.base_url
                .clone()
                .or_else(|| self.provider.default_base_url().map(str::to_owned)),
            self.model
                .clone()
                .or_else(|| self.provider.default_model(job).map(str::to_owned)),
        )
    }
}

/// What a provider fills in, so that a client can show it while the admin picks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiPreset {
    pub provider: AiProvider,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// For parsing and vision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub needs_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiJobState {
    pub job: AiJob,
    pub settings: AiJobSettings,
    /// Whether the job's key is stored. The key itself is never sent.
    pub key: SecretStatus,
    /// Whether the job can run as it is set: a provider, an address, a model
    /// and, where the provider needs one, a key that opens.
    pub ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiSettingsResponse {
    /// Whether the operator gave the server `SECRETS_KEY`. Without it no key
    /// can be saved.
    pub key_configured: bool,
    pub presets: Vec<AiPreset>,
    pub jobs: Vec<AiJobState>,
}

pub fn presets() -> Vec<AiPreset> {
    AiProvider::ALL
        .into_iter()
        .filter(|p| *p != AiProvider::None)
        .map(|provider| AiPreset {
            provider,
            base_url: provider.default_base_url().map(str::to_owned),
            model: provider.default_model(AiJob::Parsing).map(str::to_owned),
            needs_key: provider.needs_key(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tidy(
        provider: AiProvider,
        base_url: &str,
        model: &str,
    ) -> Result<AiJobSettings, AiSettingsProblem> {
        let mut settings = AiJobSettings {
            provider,
            base_url: Some(base_url.into()),
            model: Some(model.into()),
        };
        settings.tidy().map(|()| settings)
    }

    #[test]
    fn no_provider_keeps_nothing() {
        let settings = tidy(AiProvider::None, "garbage", "x").unwrap();
        assert_eq!(settings, AiJobSettings::default());
    }

    #[test]
    fn an_address_is_checked_and_tidied() {
        let ok = tidy(AiProvider::Custom, " http://localhost:4000/v1/ ", " m ").unwrap();
        assert_eq!(ok.base_url.as_deref(), Some("http://localhost:4000/v1"));
        assert_eq!(ok.model.as_deref(), Some("m"));
        for bad in [
            "ftp://x",
            "localhost:4000",
            "https://user:pw@host/v1",
            "https://",
            "https://host/v1?key=1",
            "https://ho st/v1",
        ] {
            assert_eq!(
                tidy(AiProvider::Custom, bad, "m"),
                Err(AiSettingsProblem::BaseUrl),
                "{bad}"
            );
        }
        assert_eq!(
            tidy(AiProvider::Custom, "http://h", &"m".repeat(201)),
            Err(AiSettingsProblem::Model)
        );
    }

    #[test]
    fn a_provider_fills_in_only_what_is_empty() {
        let empty = AiJobSettings {
            provider: AiProvider::Openrouter,
            ..AiJobSettings::default()
        };
        let (url, model) = empty.effective(AiJob::Parsing);
        assert_eq!(url.as_deref(), Some("https://openrouter.ai/api/v1"));
        assert!(model.is_some());
        assert_eq!(
            empty.effective(AiJob::Transcription).1.as_deref(),
            Some("openai/whisper-1")
        );
        let own = AiJobSettings {
            provider: AiProvider::Openrouter,
            base_url: Some("https://proxy.example/v1".into()),
            model: Some("mine".into()),
        };
        assert_eq!(
            own.effective(AiJob::Parsing),
            (Some("https://proxy.example/v1".into()), Some("mine".into()))
        );
    }
}
