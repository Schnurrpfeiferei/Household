use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Shopping lists and their items, personal or for a household, with the
-- version scheme of `items`. An item carries its list's household so that the
-- same visibility rule applies to both.

CREATE TABLE shopping_list_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO shopping_list_head (id, head) VALUES (1, 0);

CREATE TABLE shopping_lists (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX shopping_lists_household ON shopping_lists (household_id);
CREATE INDEX shopping_lists_owner ON shopping_lists (owner_id);

CREATE TABLE shopping_list_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    list_id BIGINT NOT NULL REFERENCES shopping_lists ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

CREATE TABLE shopping_item_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO shopping_item_head (id, head) VALUES (1, 0);

CREATE TABLE shopping_items (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    list_id      BIGINT  NOT NULL REFERENCES shopping_lists ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    amount       DOUBLE PRECISION,
    unit         TEXT,
    ticked       BOOLEAN NOT NULL DEFAULT false,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX shopping_items_list ON shopping_items (list_id);
CREATE INDEX shopping_items_household ON shopping_items (household_id);
CREATE INDEX shopping_items_owner ON shopping_items (owner_id);

CREATE TABLE shopping_item_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    item_id BIGINT NOT NULL REFERENCES shopping_items ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
