use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use platform::{BoxFuture, PlatformError, Result, Storage};

/// [`Storage`] kept in one JSON file. Meant for a handful of small settings,
/// so each operation reads or rewrites the whole file on the calling thread.
#[derive(Clone)]
pub struct FileStore {
    path: Arc<PathBuf>,
    lock: Arc<Mutex<()>>,
}

type Values = BTreeMap<String, String>;

fn storage(error: impl std::fmt::Display) -> PlatformError {
    PlatformError::Storage(error.to_string())
}

impl FileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Arc::new(path.into()),
            lock: Arc::default(),
        }
    }

    fn read(&self) -> Result<Values> {
        match fs::read(self.path.as_ref()) {
            // A corrupt settings file is not worth failing over.
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Values::new()),
            Err(e) => Err(storage(e)),
        }
    }

    fn update(&self, change: impl FnOnce(&mut Values)) -> Result<()> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut values = self.read()?;
        change(&mut values);
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(storage)?;
        }
        // Write then rename, so a crash cannot leave a half-written file.
        let temp = self.path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec(&values).map_err(storage)?).map_err(storage)?;
        fs::rename(&temp, self.path.as_ref()).map_err(storage)
    }
}

impl Storage for FileStore {
    fn get(&self, key: &str) -> BoxFuture<'static, Result<Option<String>>> {
        let result = self.read().map(|mut values| values.remove(key));
        Box::pin(async move { result })
    }

    fn set(&self, key: &str, value: &str) -> BoxFuture<'static, Result<()>> {
        let result = self.update(|values| {
            values.insert(key.to_owned(), value.to_owned());
        });
        Box::pin(async move { result })
    }

    fn remove(&self, key: &str) -> BoxFuture<'static, Result<()>> {
        let result = self.update(|values| {
            values.remove(key);
        });
        Box::pin(async move { result })
    }
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;

    use super::*;

    #[test]
    fn persists_across_instances() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/settings.json");
        let store = FileStore::new(&path);
        assert_eq!(block_on(store.get("a")).unwrap(), None);
        block_on(store.set("a", "1")).unwrap();
        block_on(store.set("b", "2")).unwrap();
        block_on(store.remove("b")).unwrap();

        let reopened = FileStore::new(&path);
        assert_eq!(block_on(reopened.get("a")).unwrap().as_deref(), Some("1"));
        assert_eq!(block_on(reopened.get("b")).unwrap(), None);
    }
}
