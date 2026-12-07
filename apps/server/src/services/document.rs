//! Documents on the server's disk. A file is written under a name the server
//! makes up, so a name from a request never reaches a path.

use std::path::PathBuf;

use crate::protocol::Uuid;
use crate::protocol::calendar::ENTRY_COLORS;
use crate::protocol::document::{
    CreateFolder, Document, DocumentsResponse, Folder, FolderDeleted, UpdateDocument, UpdateFolder,
    UploadQuery, tidy_name, type_allowed,
};
use crate::protocol::task::TaskSpace;

use super::{HouseholdService, Result, ServiceError, now_ms};

impl HouseholdService {
    pub(super) fn file_path(&self, key: Uuid) -> PathBuf {
        self.config.documents.dir.join(key.to_string())
    }

    async fn remove_file(&self, key: Uuid) {
        if let Err(error) = tokio::fs::remove_file(self.file_path(key)).await
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::error!(%error, "could not remove a document file");
        }
    }

    pub async fn documents(&self, token: &str) -> Result<DocumentsResponse> {
        let user = self.authenticate(token).await?;
        let (folders, documents) = self.store.documents(user.id).await?;
        let settings = &self.config.documents;
        Ok(DocumentsResponse {
            folders,
            documents,
            max_bytes: settings.max_bytes,
            types: settings.types.clone(),
        })
    }

    /// Keeps `bytes` as a document. `content_type` is what the client says the
    /// file is; it must be one of the allowed types.
    pub async fn upload_document(
        &self,
        token: &str,
        query: UploadQuery,
        content_type: &str,
        bytes: &[u8],
    ) -> Result<Document> {
        let user = self.authenticate(token).await?;
        let settings = &self.config.documents;
        let name = tidy_name(&query.name).ok_or(ServiceError::InvalidDocumentName)?;
        if bytes.is_empty() {
            return Err(ServiceError::BadRequest);
        }
        if bytes.len() as u64 > settings.max_bytes {
            return Err(ServiceError::FileTooLarge);
        }
        if !type_allowed(content_type, &settings.types) {
            return Err(ServiceError::FileTypeNotAllowed);
        }
        let kind = content_type
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let space = query
            .household
            .map_or(TaskSpace::Personal, TaskSpace::Household);
        let key = Uuid::new_v4();
        tokio::fs::create_dir_all(&settings.dir)
            .await
            .map_err(|_| ServiceError::Internal)?;
        tokio::fs::write(self.file_path(key), bytes)
            .await
            .map_err(|_| ServiceError::Internal)?;
        let created = self
            .store
            .create_document(
                user.id,
                space,
                query.folder,
                &name,
                &kind,
                bytes.len() as u64,
                key,
                now_ms(),
            )
            .await;
        match created {
            Ok(document) => Ok(document),
            Err(error) => {
                self.remove_file(key).await;
                Err(error.into())
            }
        }
    }

    /// A document and its bytes, for someone who can see it.
    pub async fn download_document(&self, token: &str, id: u64) -> Result<(Document, Vec<u8>)> {
        let user = self.authenticate(token).await?;
        let (document, key) = self.store.document_file(user.id, id).await?;
        let bytes = tokio::fs::read(self.file_path(key))
            .await
            .map_err(|_| ServiceError::NotFound)?;
        Ok((document, bytes))
    }

    pub async fn update_document(
        &self,
        token: &str,
        id: u64,
        update: UpdateDocument,
    ) -> Result<Document> {
        let user = self.authenticate(token).await?;
        let name = tidy_name(&update.name).ok_or(ServiceError::InvalidDocumentName)?;
        Ok(self
            .store
            .update_document(user.id, id, &name, update.folder)
            .await?)
    }

    /// Deletes the record, then the file.
    pub async fn delete_document(&self, token: &str, id: u64) -> Result<()> {
        let user = self.authenticate(token).await?;
        let key = self.store.delete_document(user.id, id).await?;
        self.remove_file(key).await;
        Ok(())
    }

    pub async fn create_folder(&self, token: &str, mut new: CreateFolder) -> Result<Folder> {
        let user = self.authenticate(token).await?;
        new.name = tidy_name(&new.name).ok_or(ServiceError::InvalidDocumentName)?;
        if !ENTRY_COLORS.contains(&new.color.as_str()) {
            return Err(ServiceError::InvalidColor);
        }
        Ok(self.store.create_folder(user.id, &new).await?)
    }

    pub async fn update_folder(
        &self,
        token: &str,
        id: u64,
        update: UpdateFolder,
    ) -> Result<Folder> {
        let user = self.authenticate(token).await?;
        let name = tidy_name(&update.name).ok_or(ServiceError::InvalidDocumentName)?;
        if !ENTRY_COLORS.contains(&update.color.as_str()) {
            return Err(ServiceError::InvalidColor);
        }
        Ok(self
            .store
            .update_folder(user.id, id, &name, &update.color)
            .await?)
    }

    /// Deletes a folder, its documents and their files.
    pub async fn delete_folder(&self, token: &str, id: u64) -> Result<FolderDeleted> {
        let user = self.authenticate(token).await?;
        let keys = self.store.delete_folder(user.id, id).await?;
        for key in &keys {
            self.remove_file(*key).await;
        }
        Ok(FolderDeleted {
            documents: keys.len() as u64,
        })
    }
}
