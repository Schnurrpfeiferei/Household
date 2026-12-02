use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Calendar entries, personal or for a household. The server assigns every id; a
-- device only sends a key per create, so that sending it again is safe. A
-- deleted entry stays as a tombstone, so other devices learn of the deletion.

CREATE TABLE calendar_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);

INSERT INTO calendar_head (id, head) VALUES (1, 0);

CREATE TABLE calendar_entries (
    id           BIGSERIAL PRIMARY KEY,
    -- Who made it. The owner of a personal entry.
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    -- Null for a personal entry. Never changed.
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    title        TEXT    NOT NULL,
    -- The name of a design token.
    color        TEXT    NOT NULL,
    -- A calendar day, `YYYY-MM-DD`: no time of day, no time zone.
    day          TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);

CREATE INDEX calendar_entries_household ON calendar_entries (household_id);
CREATE INDEX calendar_entries_owner ON calendar_entries (owner_id);

CREATE TABLE calendar_keys (
    user_id  BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key      UUID   NOT NULL,
    entry_id BIGINT NOT NULL REFERENCES calendar_entries ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
