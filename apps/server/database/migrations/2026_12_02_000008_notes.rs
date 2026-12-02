use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Plain-text notes, personal or for a household. The server assigns every id;
-- a device only sends a key per create, so that sending it again is safe. A
-- deleted note stays as a row without text, so that other devices hear of it.

-- The latest note version assigned. Locking this row orders all note changes
-- by commit, as `task_head` does for tasks.
CREATE TABLE note_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);

INSERT INTO note_head (id, head) VALUES (1, 0);

CREATE TABLE notes (
    id           BIGSERIAL PRIMARY KEY,
    -- The owner of a personal note, the creator of a household one.
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    -- Null for a personal note.
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    title        TEXT,
    body         TEXT,
    -- Milliseconds since the Unix epoch, as the creating device said.
    created      BIGINT  NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE,
    CHECK (deleted OR title IS NOT NULL OR body IS NOT NULL)
);

CREATE INDEX notes_household ON notes (household_id);
CREATE INDEX notes_owner ON notes (owner_id);

-- Which note a person's create key made.
CREATE TABLE note_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    note_id BIGINT NOT NULL REFERENCES notes ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
