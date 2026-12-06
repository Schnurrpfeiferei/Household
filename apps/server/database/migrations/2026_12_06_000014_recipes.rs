use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Recipes, personal or for a household, with the version scheme of `items`.
-- The structured part (sections, ingredients, steps, tags, nutrition) is one
-- JSONB document; the server checks it before it is stored.

CREATE TABLE recipe_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO recipe_head (id, head) VALUES (1, 0);

CREATE TABLE recipes (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    title        TEXT    NOT NULL,
    data         JSONB   NOT NULL,
    created_ms   BIGINT  NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX recipes_household ON recipes (household_id);
CREATE INDEX recipes_owner ON recipes (owner_id);

CREATE TABLE recipe_keys (
    user_id   BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key       UUID   NOT NULL,
    recipe_id BIGINT NOT NULL REFERENCES recipes ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
