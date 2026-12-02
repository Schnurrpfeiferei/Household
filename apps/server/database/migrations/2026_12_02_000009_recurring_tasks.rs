use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Recurring tasks and deleted tasks. A recurring task has a kind and an
-- interval in days, and keeps the calendar day it was last checked on and the
-- one before. A deleted task stays as a record, so that every device learns
-- of it from the next list of changes.
ALTER TABLE tasks
    ADD COLUMN repeat_kind     TEXT,
    ADD COLUMN repeat_every    INTEGER,
    ADD COLUMN repeat_checked  TEXT,
    ADD COLUMN repeat_previous TEXT,
    ADD COLUMN deleted         BOOLEAN NOT NULL DEFAULT false,
    ADD CONSTRAINT tasks_repeat CHECK (
        (repeat_kind IS NULL AND repeat_every IS NULL)
        OR (repeat_kind IN ('chore', 'maintenance', 'plant', 'pet')
            AND repeat_every BETWEEN 1 AND 365)
    );
"#;
