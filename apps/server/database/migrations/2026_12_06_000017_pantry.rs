use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The pantry: staples that recipes leave off shopping lists. One per person
-- and one per household, made the first time it is used, so that an emptied
-- pantry stays empty.

CREATE TABLE pantries (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT REFERENCES households ON DELETE CASCADE
);
CREATE UNIQUE INDEX pantries_personal ON pantries (owner_id) WHERE household_id IS NULL;
CREATE UNIQUE INDEX pantries_household ON pantries (household_id) WHERE household_id IS NOT NULL;

CREATE TABLE pantry_staples (
    id        BIGSERIAL PRIMARY KEY,
    pantry_id BIGINT NOT NULL REFERENCES pantries ON DELETE CASCADE,
    name      TEXT   NOT NULL,
    name_key  TEXT   NOT NULL,
    UNIQUE (pantry_id, name_key)
);
"#;
