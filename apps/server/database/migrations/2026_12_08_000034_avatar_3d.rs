use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The 3D avatar replaces the flat one (#127). Nothing is deployed, so the flat
-- avatar's data is dropped, not migrated: the tables below held flat items (cap,
-- crown, ...) and flat look keys (hair style, face) that no longer exist.
DROP TABLE avatar_worn;
DROP TABLE equipment;
DROP TABLE avatars;

-- Equipment chests of the old kind, opened or not, gave flat items; the key is
-- gone from the catalog (clothing chests have the key `clothing`).
DELETE FROM chests WHERE key = 'equipment';

-- The two free colours, as hex values from the manifest, and nothing else:
-- hair style, top, bottom and shoes are items, and faces are never chosen.
-- One row per person, made the first time the avatar is read.
CREATE TABLE avatars (
    user_id    BIGINT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    skin       TEXT        NOT NULL,
    hair_color TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Items a clothing chest unlocked. The items everyone has from the start have
-- no row: the server adds them to what it returns. Each colour is its own item.
CREATE TABLE wardrobe (
    user_id  BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    item     TEXT        NOT NULL,
    rarity   TEXT        NOT NULL,
    first_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, item)
);

-- What is worn: at most one item per slot. The server checks that the item is
-- unlocked and fits the slot before it writes; a default item has no wardrobe
-- row, so there is no foreign key. No row for shoes means bare feet.
CREATE TABLE avatar_worn (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    slot    TEXT   NOT NULL,
    item    TEXT   NOT NULL,
    PRIMARY KEY (user_id, slot)
);
"#;
