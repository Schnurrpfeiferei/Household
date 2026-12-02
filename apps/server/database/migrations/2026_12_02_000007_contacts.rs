use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Contacts, personal or for a household. The server assigns every id; a device
-- only sends a key per create, so that sending it again is safe.

-- The latest contact version assigned; see `task_head`.
CREATE TABLE contact_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);

INSERT INTO contact_head (id, head) VALUES (1, 0);

CREATE TABLE contacts (
    id           BIGSERIAL PRIMARY KEY,
    -- The owner of a personal contact, the creator of a household one.
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    -- Null for a personal contact.
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    role         TEXT,
    phone        TEXT,
    email        TEXT,
    note         TEXT,
    -- A deleted contact stays as an empty record so that devices learn of it.
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);

CREATE INDEX contacts_household ON contacts (household_id);
CREATE INDEX contacts_owner ON contacts (owner_id);

-- Which contact a person's create key made.
CREATE TABLE contact_keys (
    user_id    BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key        UUID   NOT NULL,
    contact_id BIGINT NOT NULL REFERENCES contacts ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
