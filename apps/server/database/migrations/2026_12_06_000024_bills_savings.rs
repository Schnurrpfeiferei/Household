use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Bills that come back, savings goals and their deposits, personal or for a
-- household, with the version scheme of `items`. Amounts are whole cents.

CREATE TABLE bill_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO bill_head (id, head) VALUES (1, 0);

CREATE TABLE bills (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT   NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT   REFERENCES households ON DELETE CASCADE,
    name         TEXT     NOT NULL,
    amount_cents BIGINT   NOT NULL,
    due          TEXT     NOT NULL,
    -- The day of the month the bill was first due on, so that 31 January,
    -- 28 February and 31 March stay at the end of the month.
    anchor       SMALLINT NOT NULL,
    repeat       TEXT     NOT NULL,
    category_id  BIGINT   REFERENCES expense_categories ON DELETE SET NULL,
    last_payer   BIGINT   REFERENCES users ON DELETE SET NULL,
    last_split   JSONB,
    deleted      BOOLEAN  NOT NULL DEFAULT false,
    version      BIGINT   NOT NULL UNIQUE
);
CREATE INDEX bills_household ON bills (household_id);
CREATE INDEX bills_owner ON bills (owner_id);

CREATE TABLE bill_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    bill_id BIGINT NOT NULL REFERENCES bills ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

-- A payment key that was used: paying again with it changes nothing.
CREATE TABLE bill_payments (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    bill_id BIGINT NOT NULL REFERENCES bills ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

CREATE TABLE saving_goal_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO saving_goal_head (id, head) VALUES (1, 0);

CREATE TABLE saving_goals (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    target_cents BIGINT  NOT NULL,
    target_day   TEXT,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX saving_goals_household ON saving_goals (household_id);
CREATE INDEX saving_goals_owner ON saving_goals (owner_id);

CREATE TABLE saving_goal_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    goal_id BIGINT NOT NULL REFERENCES saving_goals ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

CREATE TABLE saving_entry_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO saving_entry_head (id, head) VALUES (1, 0);

-- A deposit (positive) or a withdrawal (negative).
CREATE TABLE saving_entries (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    goal_id      BIGINT  NOT NULL REFERENCES saving_goals ON DELETE CASCADE,
    amount_cents BIGINT  NOT NULL,
    day          TEXT    NOT NULL,
    note         TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX saving_entries_goal ON saving_entries (goal_id);
CREATE INDEX saving_entries_household ON saving_entries (household_id);
CREATE INDEX saving_entries_owner ON saving_entries (owner_id);

CREATE TABLE saving_entry_keys (
    user_id  BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key      UUID   NOT NULL,
    entry_id BIGINT NOT NULL REFERENCES saving_entries ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
