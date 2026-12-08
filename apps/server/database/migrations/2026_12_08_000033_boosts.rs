use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Boost items (#121): one-use items for creatures that a boost chest drops.
-- Which items exist and what they do lives in the catalog in code, so these
-- tables hold keys and counts only.

-- The items a person has. Duplicates stack; using one takes one off the count.
CREATE TABLE boost_items (
    user_id  BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    item     TEXT        NOT NULL,
    rarity   TEXT        NOT NULL,
    count    INTEGER     NOT NULL CHECK (count >= 0),
    first_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, item)
);

-- What a use did, by the request id the client chose, so that a request that
-- is repeated uses one item only and gets the same answer.
CREATE TABLE boost_uses (
    user_id    BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    request_id TEXT        NOT NULL,
    result     TEXT        NOT NULL,
    used_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, request_id)
);

-- The permanent gains of stat boosters, per creature and stat. Creatures owned
-- before this change have none.
ALTER TABLE creatures
    ADD COLUMN bonus_health  INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN bonus_attack  INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN bonus_defense INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN bonus_speed   INTEGER NOT NULL DEFAULT 0;
-- (What a boost chest gave is kept in `chests.item`, as for equipment.)
"#;
