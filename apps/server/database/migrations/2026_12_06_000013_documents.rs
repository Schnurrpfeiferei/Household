use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Documents kept on the server's disk. The bytes live in the documents folder
-- under `storage_key`; a name given by a person is only text.

CREATE TABLE document_folders (
    id           BIGSERIAL PRIMARY KEY,
    -- The creator.
    owner_id     BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    -- Null for a personal folder.
    household_id BIGINT REFERENCES households ON DELETE CASCADE,
    name         TEXT   NOT NULL,
    color        TEXT   NOT NULL
);
CREATE INDEX document_folders_household ON document_folders (household_id);
CREATE INDEX document_folders_owner ON document_folders (owner_id);

CREATE TABLE documents (
    id           BIGSERIAL PRIMARY KEY,
    -- The uploader.
    owner_id     BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT REFERENCES households ON DELETE CASCADE,
    folder_id    BIGINT REFERENCES document_folders ON DELETE CASCADE,
    name         TEXT   NOT NULL,
    content_type TEXT   NOT NULL,
    size         BIGINT NOT NULL,
    storage_key  UUID   NOT NULL UNIQUE,
    created_ms   BIGINT NOT NULL
);
CREATE INDEX documents_household ON documents (household_id);
CREATE INDEX documents_owner ON documents (owner_id);
CREATE INDEX documents_folder ON documents (folder_id);
"#;
