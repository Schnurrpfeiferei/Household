use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Who did what (household focus). Ticking a household task, or checking a
-- recurring one, adds a row; taking the tick back removes the latest row of that
-- person for that task. Personal tasks are not logged: nobody else sees them.
CREATE TABLE chore_log (
    id           BIGSERIAL   PRIMARY KEY,
    household_id BIGINT      NOT NULL REFERENCES households ON DELETE CASCADE,
    user_id      BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    task_id      BIGINT      NOT NULL,
    title        TEXT        NOT NULL,
    done_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX chore_log_household ON chore_log (household_id, done_at DESC);
"#;
