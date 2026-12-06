use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The home inventory: items, personal or for a household. The server assigns
-- every id; a device only sends a key per create, so that sending it again is
-- safe.

-- The latest item version assigned; see `task_head`.
CREATE TABLE item_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);

INSERT INTO item_head (id, head) VALUES (1, 0);

CREATE TABLE items (
    id           BIGSERIAL PRIMARY KEY,
    -- The owner of a personal item, the creator of a household one.
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    -- Null for a personal item.
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    place        TEXT,
    -- At least 1, except in a deleted item.
    quantity     INTEGER NOT NULL CHECK (quantity >= 0),
    note         TEXT,
    -- A deleted item stays as an empty record so that devices learn of it.
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);

CREATE INDEX items_household ON items (household_id);
CREATE INDEX items_owner ON items (owner_id);

-- Which item a person's create key made.
CREATE TABLE item_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    item_id BIGINT NOT NULL REFERENCES items ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
