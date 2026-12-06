use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Monthly budgets, in total (no category) or for one expense category. They
-- apply to every month. Version scheme of `items`.

CREATE TABLE budget_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO budget_head (id, head) VALUES (1, 0);

CREATE TABLE budgets (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    category_id  BIGINT  REFERENCES expense_categories ON DELETE CASCADE,
    amount_cents BIGINT  NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX budgets_household ON budgets (household_id);
CREATE INDEX budgets_owner ON budgets (owner_id);
CREATE INDEX budgets_category ON budgets (category_id);

CREATE TABLE budget_keys (
    user_id   BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key       UUID   NOT NULL,
    budget_id BIGINT NOT NULL REFERENCES budgets ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
