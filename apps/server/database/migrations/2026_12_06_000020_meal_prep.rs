use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- A leftover meal points at the meal that cooked the batch. The shopping
-- list buys the whole batch on the cooking meal and nothing for a leftover.
ALTER TABLE meal_entries ADD COLUMN leftover_of BIGINT REFERENCES meal_entries ON DELETE SET NULL;
CREATE INDEX meal_entries_leftover ON meal_entries (leftover_of);
"#;
