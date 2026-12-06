use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Receipts with their items, personal or for a household, with the version
-- scheme of `items`. Amounts are whole cents. The items are one JSONB document;
-- the server checks it before it is stored.

CREATE TABLE receipt_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO receipt_head (id, head) VALUES (1, 0);

CREATE TABLE receipts (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    shop         TEXT    NOT NULL,
    day          TEXT    NOT NULL,
    total_cents  BIGINT  NOT NULL,
    items        JSONB   NOT NULL,
    photo_id     BIGINT  REFERENCES documents ON DELETE SET NULL,
    converted    BOOLEAN NOT NULL DEFAULT false,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX receipts_household ON receipts (household_id);
CREATE INDEX receipts_owner ON receipts (owner_id);

CREATE TABLE receipt_keys (
    user_id    BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key        UUID   NOT NULL,
    receipt_id BIGINT NOT NULL REFERENCES receipts ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
