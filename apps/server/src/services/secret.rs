//! Secrets the server obtains or is handed later, such as an OAuth token it
//! got from a provider (#44). They are encrypted in the database with
//! `SECRETS_KEY`, kept apart from ordinary settings, and have no route: no
//! client can read or write one, and the server code that needs one asks here.

use laravel::crypt::{Cipher, Encrypter};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::{HouseholdService, Result, ServiceError};
use crate::protocol::secret::{
    ADMIN_SECRET_NAMES, SecretChange, SecretState, SecretStatus, SecretsResponse,
};

pub use crate::protocol::secret::MAX_SECRET_CHARS;

/// A secret in memory. It prints as `[redacted]`, cannot be serialized or
/// displayed, and is overwritten when dropped.
#[derive(Clone)]
pub struct Secret(Zeroizing<String>);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    /// The secret itself. Pass it on to the call that needs it and nowhere
    /// else: not to a log, an error or a response.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret([redacted])")
    }
}

/// What is encrypted: the value and the name it is stored under, so that a
/// ciphertext copied onto another row is refused.
#[derive(Serialize, Deserialize)]
struct Sealed {
    name: String,
    value: String,
}

/// Builds the encrypter for `SECRETS_KEY`, which is 32 random bytes in base64
/// (a `base64:` prefix is allowed). No key is allowed; a bad one is not.
pub(super) fn encrypter(key: Option<&Secret>) -> Result<Option<Encrypter>> {
    let Some(key) = key else { return Ok(None) };
    let key = key.expose();
    let key = if key.starts_with("base64:") {
        Zeroizing::new(key.to_owned())
    } else {
        Zeroizing::new(format!("base64:{key}"))
    };
    Encrypter::new(key.as_bytes(), Cipher::Aes256Gcm)
        .map(Some)
        .map_err(|_| ServiceError::InvalidSecretsKey)
}

/// Opens `ciphertext` as the secret `name`: it fails for another key, for
/// altered bytes and for a value that was sealed under a different name.
fn open(encrypter: &Encrypter, name: &str, ciphertext: &str) -> Option<Secret> {
    let plain = Zeroizing::new(encrypter.decrypt_string(ciphertext).ok()?);
    let sealed: Sealed = serde_json::from_str(&plain).ok()?;
    (sealed.name == name).then(|| Secret::new(sealed.value))
}

fn valid_name(name: &str) -> Result<()> {
    let ok = (1..=100).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if ok {
        Ok(())
    } else {
        Err(ServiceError::InvalidSetting)
    }
}

impl HouseholdService {
    /// Saves a secret under `name` (lower case letters, digits and
    /// underscores), replacing any earlier one. Needs `SECRETS_KEY`; without
    /// it nothing is saved and the answer says why.
    pub async fn store_secret(&self, name: &str, value: Secret) -> Result<()> {
        valid_name(name)?;
        let length = value.expose().chars().count();
        if length == 0 || length > MAX_SECRET_CHARS {
            return Err(ServiceError::InvalidSetting);
        }
        let encrypter = self
            .secrets
            .as_ref()
            .ok_or(ServiceError::SecretsKeyMissing)?;
        let sealed = Zeroizing::new(
            serde_json::to_string(&Sealed {
                name: name.to_owned(),
                value: value.expose().to_owned(),
            })
            .map_err(|_| ServiceError::Internal)?,
        );
        let ciphertext = encrypter
            .encrypt_string(&sealed)
            .map_err(|_| ServiceError::Internal)?;
        self.store.set_secret_ciphertext(name, &ciphertext).await?;
        Ok(())
    }

    /// The secret stored under `name`. `None` when there is none, or when the
    /// current key cannot open it (the key changed): the caller then asks for
    /// the secret again. Read on every use, so a replaced secret works at once.
    pub async fn secret(&self, name: &str) -> Result<Option<Secret>> {
        valid_name(name)?;
        let Some(ciphertext) = self.store.secret_ciphertext(name).await? else {
            return Ok(None);
        };
        let opened = self
            .secrets
            .as_ref()
            .and_then(|e| open(e, name, &ciphertext));
        if opened.is_none() {
            tracing::warn!(
                setting = name,
                "a stored secret cannot be opened with SECRETS_KEY"
            );
        }
        Ok(opened)
    }

    /// The admin's view of the secrets they may replace. Never holds a value.
    /// Anyone else gets [`ServiceError::NotFound`].
    pub async fn secrets(&self, token: &str) -> Result<SecretsResponse> {
        self.require_admin(token).await?;
        let mut secrets = Vec::with_capacity(ADMIN_SECRET_NAMES.len());
        for name in ADMIN_SECRET_NAMES {
            secrets.push(self.secret_state(name).await?);
        }
        Ok(SecretsResponse {
            key_configured: self.secrets.is_some(),
            secrets,
        })
    }

    pub(super) async fn secret_state(&self, name: &str) -> Result<SecretState> {
        let status = match self.store.secret_ciphertext(name).await? {
            None => SecretStatus::NotSet,
            Some(ciphertext) => match self
                .secrets
                .as_ref()
                .and_then(|e| open(e, name, &ciphertext))
            {
                Some(_) => SecretStatus::Set,
                None => SecretStatus::Unreadable,
            },
        };
        Ok(SecretState {
            name: name.to_owned(),
            status,
        })
    }

    /// Replaces or removes one of the admin's secrets. Admin only. Saving
    /// needs `SECRETS_KEY`; removing does not. Takes effect for the next
    /// [`secret`](Self::secret) call, with no restart. The answer is the new
    /// state, never the value.
    pub async fn change_secret(
        &self,
        token: &str,
        name: &str,
        change: SecretChange,
    ) -> Result<SecretState> {
        self.require_admin(token).await?;
        if !ADMIN_SECRET_NAMES.contains(&name) {
            return Err(ServiceError::NotFound);
        }
        match change {
            SecretChange::Clear => self.clear_secret(name).await?,
            SecretChange::Replace { value } => self.store_secret(name, Secret::new(value)).await?,
        }
        self.secret_state(name).await
    }

    /// Removes the secret stored under `name`. Needs no key.
    pub async fn clear_secret(&self, name: &str) -> Result<()> {
        valid_name(name)?;
        Ok(self.store.clear_secret(name).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encrypter_for(key: &str) -> Encrypter {
        encrypter(Some(&Secret::new(key.to_owned())))
            .unwrap()
            .unwrap()
    }

    fn seal(encrypter: &Encrypter, name: &str, value: &str) -> String {
        let sealed = serde_json::to_string(&Sealed {
            name: name.into(),
            value: value.into(),
        })
        .unwrap();
        encrypter.encrypt_string(&sealed).unwrap()
    }

    const KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
    const OTHER: &str = "HyAhIiMkJSYnKCkqKywtLi8wMTIzNDU2Nzg5Ojs8PT4=";

    #[test]
    fn a_secret_opens_only_for_its_name_and_key() {
        let mine = encrypter_for(KEY);
        let sealed = seal(&mine, "openrouter_token", "sk-secret");
        assert!(!sealed.contains("sk-secret"));
        assert_eq!(
            open(&mine, "openrouter_token", &sealed).unwrap().expose(),
            "sk-secret"
        );
        // Copied onto another row.
        assert!(open(&mine, "other", &sealed).is_none());
        // Another key, with or without the `base64:` prefix, and altered bytes.
        assert!(open(&encrypter_for(OTHER), "openrouter_token", &sealed).is_none());
        assert!(
            open(
                &encrypter_for(&format!("base64:{KEY}")),
                "openrouter_token",
                &sealed
            )
            .is_some()
        );
        assert!(open(&mine, "openrouter_token", &format!("{sealed}x")).is_none());
        assert!(open(&mine, "openrouter_token", "not a payload").is_none());
    }

    #[test]
    fn a_bad_key_is_refused_and_no_key_is_allowed() {
        assert!(encrypter(None).unwrap().is_none());
        for bad in [
            "",
            "short",
            "%%%not base64%%%",
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwd",
        ] {
            assert!(matches!(
                encrypter(Some(&Secret::new(bad.into()))),
                Err(ServiceError::InvalidSecretsKey)
            ));
        }
    }

    #[test]
    fn a_secret_prints_as_redacted() {
        let secret = Secret::new("sk-secret".into());
        assert!(!format!("{secret:?}").contains("sk-secret"));
    }
}
