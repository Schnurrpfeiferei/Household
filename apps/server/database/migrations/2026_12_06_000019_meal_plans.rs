use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Meal plans and the recipes in their slots, personal or for a household, with
-- the version scheme of `items`.

CREATE TABLE meal_plan_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO meal_plan_head (id, head) VALUES (1, 0);

CREATE TABLE meal_plans (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX meal_plans_household ON meal_plans (household_id);
CREATE INDEX meal_plans_owner ON meal_plans (owner_id);

CREATE TABLE meal_plan_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    plan_id BIGINT NOT NULL REFERENCES meal_plans ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

CREATE TABLE meal_entry_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO meal_entry_head (id, head) VALUES (1, 0);

CREATE TABLE meal_entries (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    plan_id      BIGINT  NOT NULL REFERENCES meal_plans ON DELETE CASCADE,
    day          TEXT    NOT NULL,
    slot         TEXT    NOT NULL,
    recipe_id    BIGINT  NOT NULL REFERENCES recipes ON DELETE CASCADE,
    servings     INTEGER NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX meal_entries_plan ON meal_entries (plan_id, day);
CREATE INDEX meal_entries_recipe ON meal_entries (recipe_id);
CREATE INDEX meal_entries_household ON meal_entries (household_id);
CREATE INDEX meal_entries_owner ON meal_entries (owner_id);

CREATE TABLE meal_entry_keys (
    user_id  BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key      UUID   NOT NULL,
    entry_id BIGINT NOT NULL REFERENCES meal_entries ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
