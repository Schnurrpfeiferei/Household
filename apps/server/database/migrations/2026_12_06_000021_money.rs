use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Expenses and their categories, personal or for a household, with the version
-- scheme of `items`. Amounts are whole cents.

CREATE TABLE expense_category_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO expense_category_head (id, head) VALUES (1, 0);

CREATE TABLE expense_categories (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX expense_categories_household ON expense_categories (household_id);
CREATE INDEX expense_categories_owner ON expense_categories (owner_id);

CREATE TABLE expense_category_keys (
    user_id     BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key         UUID   NOT NULL,
    category_id BIGINT NOT NULL REFERENCES expense_categories ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

CREATE TABLE expense_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO expense_head (id, head) VALUES (1, 0);

CREATE TABLE expenses (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    amount_cents BIGINT  NOT NULL,
    day          TEXT    NOT NULL,
    category_id  BIGINT  REFERENCES expense_categories ON DELETE SET NULL,
    note         TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX expenses_household ON expenses (household_id, day);
CREATE INDEX expenses_owner ON expenses (owner_id, day);
CREATE INDEX expenses_category ON expenses (category_id);

CREATE TABLE expense_keys (
    user_id    BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key        UUID   NOT NULL,
    expense_id BIGINT NOT NULL REFERENCES expenses ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

-- One currency per space; a space without a row uses the euro.
CREATE TABLE money_currencies (
    owner_id     BIGINT REFERENCES users ON DELETE CASCADE,
    household_id BIGINT REFERENCES households ON DELETE CASCADE,
    currency     TEXT   NOT NULL,
    CHECK ((owner_id IS NULL) <> (household_id IS NULL))
);
CREATE UNIQUE INDEX money_currencies_owner ON money_currencies (owner_id) WHERE owner_id IS NOT NULL;
CREATE UNIQUE INDEX money_currencies_household ON money_currencies (household_id) WHERE household_id IS NOT NULL;
"#;
