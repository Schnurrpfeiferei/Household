//! In-memory [`Storage`] and [`Keychain`], for tests and throwaway sessions.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::{BoxFuture, Keychain, Result, Storage};

/// A key-value map that implements both [`Storage`] and [`Keychain`]. Clones
/// share the same data.
#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    values: Arc<Mutex<HashMap<String, String>>>,
}

impl MemoryStore {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.values.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads a value synchronously.
    pub fn peek(&self, key: &str) -> Option<String> {
        self.lock().get(key).cloned()
    }

    /// Writes a value synchronously.
    pub fn insert(&self, key: &str, value: &str) {
        self.lock().insert(key.to_owned(), value.to_owned());
    }

    fn delete(&self, key: &str) {
        self.lock().remove(key);
    }
}

macro_rules! impl_kv {
    ($trait:ident) => {
        impl $trait for MemoryStore {
            fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>> {
                let value = self.peek(key);
                Box::pin(async move { Ok(value) })
            }

            fn set(&self, key: &str, value: &str) -> BoxFuture<'static, Result<()>> {
                self.insert(key, value);
                Box::pin(async { Ok(()) })
            }

            fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>> {
                self.delete(key);
                Box::pin(async { Ok(()) })
            }
        }
    };
}

impl_kv!(Storage);
impl_kv!(Keychain);
