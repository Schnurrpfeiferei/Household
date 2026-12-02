use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- To-do tasks, personal or for a household. The server assigns every id; a
-- device only sends a key per create, so that sending it again is safe.

-- The latest task version assigned. Locking this row orders all task changes
-- by commit, so a client that asks for "after version N" never misses a change
-- that committed late, which a sequence would allow.
CREATE TABLE task_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);

INSERT INTO task_head (id, head) VALUES (1, 0);

CREATE TABLE tasks (
    id           BIGSERIAL PRIMARY KEY,
    -- The owner of a personal task, the creator of a household one.
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    -- Null for a personal task.
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    title        TEXT    NOT NULL,
    note         TEXT,
    -- A calendar day, `YYYY-MM-DD`.
    due          TEXT,
    assignee_id  BIGINT  REFERENCES users ON DELETE SET NULL,
    done         BOOLEAN NOT NULL,
    version      BIGINT  NOT NULL UNIQUE
);

CREATE INDEX tasks_household ON tasks (household_id);
CREATE INDEX tasks_owner ON tasks (owner_id);

-- Which task a person's create key made.
CREATE TABLE task_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    task_id BIGINT NOT NULL REFERENCES tasks ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
