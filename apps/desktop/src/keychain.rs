//! The OS credential store: Keychain on macOS, Credential Manager on Windows,
//! the Secret Service on Linux.

use keyring::{Entry, Error};
use platform::{BoxFuture, Keychain, PlatformError, Result};

pub struct OsKeychain {
    service: String,
}

impl OsKeychain {
    pub fn new(profile: &str) -> Self {
        Self {
            service: format!("schnurrpfeiferei-household.{profile}"),
        }
    }

    /// Runs a blocking keychain call away from the async worker threads.
    fn run<T: Send + 'static>(
        &self,
        key: &str,
        operation: impl FnOnce(&Entry) -> keyring::Result<T> + Send + 'static,
    ) -> BoxFuture<'static, Result<T>> {
        let service = self.service.clone();
        let key = key.to_owned();
        let (sender, receiver) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = Entry::new(&service, &key).and_then(|entry| operation(&entry));
            let _ = sender.send(result);
        });
        Box::pin(async move {
            receiver
                .await
                .map_err(|e| PlatformError::Storage(e.to_string()))?
                .map_err(|e| PlatformError::Storage(e.to_string()))
        })
    }
}

fn missing_is_none<T>(result: keyring::Result<T>) -> keyring::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(Error::NoEntry) => Ok(None),
        Err(error) => Err(error),
    }
}

impl Keychain for OsKeychain {
    fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>> {
        self.run(key, |entry| missing_is_none(entry.get_password()))
    }

    fn set(&self, key: &str, secret: &str) -> BoxFuture<'static, Result<()>> {
        let secret = secret.to_owned();
        self.run(key, move |entry| entry.set_password(&secret))
    }

    fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>> {
        self.run(key, |entry| {
            missing_is_none(entry.delete_credential()).map(drop)
        })
    }
}
