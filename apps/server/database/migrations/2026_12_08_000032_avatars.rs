use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Avatars (#120): the base look a person chose, the equipment they own and
-- what they wear. Which values exist (skin tones, hair, faces, equipment) lives
-- in the catalog in code, so these tables hold keys only and the server checks
-- every key against the catalog before it writes one.

-- One row per person, made the first time the avatar is read, with the
-- default look. The base look is free to change at any time.
CREATE TABLE avatars (
    user_id    BIGINT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    skin       TEXT        NOT NULL,
    hair_style TEXT        NOT NULL,
    hair_color TEXT        NOT NULL,
    face       TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Equipment a person found, with a count for duplicates.
CREATE TABLE equipment (
    user_id  BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    item     TEXT        NOT NULL,
    rarity   TEXT        NOT NULL,
    count    INTEGER     NOT NULL,
    first_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, item)
);

-- What is worn: at most one item per slot, and one the person owns.
CREATE TABLE avatar_worn (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    slot    TEXT   NOT NULL,
    item    TEXT   NOT NULL,
    PRIMARY KEY (user_id, slot),
    FOREIGN KEY (user_id, item) REFERENCES equipment (user_id, item)
);

-- What an equipment chest gave, kept so that opening it again shows the same
-- item and adds it once. (A creature chest keeps its creature in `species`.)
ALTER TABLE chests ADD COLUMN item TEXT;
"#;
