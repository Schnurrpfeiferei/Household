//! Storage of document and folder records. The bytes are on disk, kept by the
//! service; this holds who owns what and what it is called.

use super::*;
use crate::protocol::document::{CreateFolder, Document, Folder};

/// Whether the caller `$1` may change a row `t`: they made it, or it is a
/// household's and they own the household.
const CAN_CHANGE: &str = "(t.owner_id = $1 OR (t.household_id IS NOT NULL AND EXISTS (
        SELECT 1 FROM household_members m
        WHERE m.household_id = t.household_id AND m.user_id = $1 AND m.is_owner)))";

fn space_of(household: Option<i64>) -> TaskSpace {
    household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id)))
}

fn folder_columns() -> String {
    format!("t.id, t.household_id, t.name, t.color, {CAN_CHANGE} AS can_change")
}

fn document_columns() -> String {
    format!(
        "t.id, t.household_id, t.folder_id, t.name, t.content_type, t.size, t.created_ms, \
         t.storage_key, {CAN_CHANGE} AS can_change"
    )
}

fn folder(row: &PgRow) -> core::result::Result<Folder, laravel::db::sqlx::Error> {
    Ok(Folder {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        name: row.try_get("name")?,
        color: row.try_get("color")?,
        can_change: row.try_get("can_change")?,
    })
}

fn document(row: &PgRow) -> core::result::Result<Document, laravel::db::sqlx::Error> {
    let folder: Option<i64> = row.try_get("folder_id")?;
    Ok(Document {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        folder: folder.map(from_db),
        name: row.try_get("name")?,
        content_type: row.try_get("content_type")?,
        size: from_db(row.try_get("size")?),
        created_ms: from_db(row.try_get("created_ms")?),
        can_change: row.try_get("can_change")?,
    })
}

async fn household_column(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
) -> Result<Option<i64>> {
    match space {
        TaskSpace::Personal => Ok(None),
        TaskSpace::Household(id) => {
            membership(connection, user, to_db(id)).await?;
            Ok(Some(to_db(id)))
        }
    }
}

async fn visible_folder(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<(Folder, bool)> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {} FROM document_folders t WHERE t.id = $2 AND {VISIBLE_TO}",
            folder_columns()
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchDocument)?;
    let found = folder(&row)?;
    let can = found.can_change;
    Ok((found, can))
}

/// A document may only be in a folder of its own space.
async fn check_folder(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    folder_id: Option<u64>,
) -> Result<()> {
    let Some(id) = folder_id else { return Ok(()) };
    match visible_folder(connection, user, id).await {
        Ok((found, _)) if found.space == space => Ok(()),
        Ok(_) | Err(StoreError::NoSuchDocument) => Err(StoreError::InvalidFolder),
        Err(other) => Err(other),
    }
}

pub(super) async fn visible_document(
    connection: &mut Tx<'_>,
    user: UserId,
    id: u64,
) -> Result<(Document, Uuid)> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {} FROM documents t WHERE t.id = $2 AND {VISIBLE_TO}",
            document_columns()
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchDocument)?;
    Ok((document(&row)?, row.try_get("storage_key")?))
}

impl Repository {
    /// Every folder and document `user` can see, folders by name and
    /// documents newest first.
    pub async fn documents(&self, user: UserId) -> Result<(Vec<Folder>, Vec<Document>)> {
        let mut tx = conn()?.begin().await?;
        let folders = tx
            .query(AssertSqlSafe(format!(
                "SELECT {} FROM document_folders t WHERE {VISIBLE_TO} ORDER BY lower(t.name), t.id",
                folder_columns()
            )))
            .bind(to_db(user.0))
            .fetch_all()
            .await?
            .iter()
            .map(folder)
            .collect::<core::result::Result<_, _>>()?;
        let documents = tx
            .query(AssertSqlSafe(format!(
                "SELECT {} FROM documents t WHERE {VISIBLE_TO} ORDER BY t.created_ms DESC, t.id DESC",
                document_columns()
            )))
            .bind(to_db(user.0))
            .fetch_all()
            .await?
            .iter()
            .map(document)
            .collect::<core::result::Result<_, _>>()?;
        Ok((folders, documents))
    }

    /// Records a document whose bytes are already on disk under `key`.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_document(
        &self,
        user: UserId,
        space: TaskSpace,
        folder_id: Option<u64>,
        name: &str,
        content_type: &str,
        size: u64,
        key: Uuid,
        now_ms: u64,
    ) -> Result<Document> {
        let mut tx = conn()?.begin().await?;
        let household = household_column(&mut tx, user, space).await?;
        check_folder(&mut tx, user, space, folder_id).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "WITH t AS (INSERT INTO documents (owner_id, household_id, folder_id, name,
                    content_type, size, storage_key, created_ms)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *)
                 SELECT {} FROM t",
                document_columns()
            )))
            .bind(to_db(user.0))
            .bind(household)
            .bind(folder_id.map(to_db))
            .bind(name)
            .bind(content_type)
            .bind(to_db(size))
            .bind(key)
            .bind(to_db(now_ms))
            .fetch_one()
            .await?;
        let created = document(&row)?;
        tx.commit().await?;
        Ok(created)
    }

    /// The document and where its bytes are, for someone who can see it.
    pub async fn document_file(&self, user: UserId, id: u64) -> Result<(Document, Uuid)> {
        let mut tx = conn()?.begin().await?;
        visible_document(&mut tx, user, id).await
    }

    /// Renames a document and moves it. Only whoever may change it.
    pub async fn update_document(
        &self,
        user: UserId,
        id: u64,
        name: &str,
        folder_id: Option<u64>,
    ) -> Result<Document> {
        let mut tx = conn()?.begin().await?;
        let (mut found, _) = visible_document(&mut tx, user, id).await?;
        if !found.can_change {
            return Err(StoreError::NotUploader);
        }
        check_folder(&mut tx, user, found.space, folder_id).await?;
        tx.query("UPDATE documents SET name = $2, folder_id = $3 WHERE id = $1")
            .bind(to_db(id))
            .bind(name)
            .bind(folder_id.map(to_db))
            .execute()
            .await?;
        found.name = name.to_owned();
        found.folder = folder_id;
        tx.commit().await?;
        Ok(found)
    }

    /// Removes the record and returns where its bytes are.
    pub async fn delete_document(&self, user: UserId, id: u64) -> Result<Uuid> {
        let mut tx = conn()?.begin().await?;
        let (found, key) = visible_document(&mut tx, user, id).await?;
        if !found.can_change {
            return Err(StoreError::NotUploader);
        }
        tx.query("DELETE FROM documents WHERE id = $1")
            .bind(to_db(id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(key)
    }

    pub async fn create_folder(&self, user: UserId, new: &CreateFolder) -> Result<Folder> {
        let mut tx = conn()?.begin().await?;
        let household = household_column(&mut tx, user, new.space).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "WITH t AS (INSERT INTO document_folders (owner_id, household_id, name, color)
                 VALUES ($1, $2, $3, $4) RETURNING *)
                 SELECT {} FROM t",
                folder_columns()
            )))
            .bind(to_db(user.0))
            .bind(household)
            .bind(&new.name)
            .bind(&new.color)
            .fetch_one()
            .await?;
        let created = folder(&row)?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn update_folder(
        &self,
        user: UserId,
        id: u64,
        name: &str,
        color: &str,
    ) -> Result<Folder> {
        let mut tx = conn()?.begin().await?;
        let (mut found, can) = visible_folder(&mut tx, user, id).await?;
        if !can {
            return Err(StoreError::NotUploader);
        }
        tx.query("UPDATE document_folders SET name = $2, color = $3 WHERE id = $1")
            .bind(to_db(id))
            .bind(name)
            .bind(color)
            .execute()
            .await?;
        found.name = name.to_owned();
        found.color = color.to_owned();
        tx.commit().await?;
        Ok(found)
    }

    /// Deletes a folder and its documents; returns where their bytes are.
    pub async fn delete_folder(&self, user: UserId, id: u64) -> Result<Vec<Uuid>> {
        let mut tx = conn()?.begin().await?;
        let (_, can) = visible_folder(&mut tx, user, id).await?;
        if !can {
            return Err(StoreError::NotUploader);
        }
        let keys = tx
            .query("SELECT storage_key FROM documents WHERE folder_id = $1")
            .bind(to_db(id))
            .fetch_all()
            .await?
            .iter()
            .map(|row| row.try_get("storage_key"))
            .collect::<core::result::Result<Vec<Uuid>, _>>()?;
        tx.query("DELETE FROM document_folders WHERE id = $1")
            .bind(to_db(id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(keys)
    }
}
