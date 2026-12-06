use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Who paid a household expense and how it is split. Both are empty for a
-- personal expense; an expense without a split is not shared.

ALTER TABLE expenses ADD COLUMN payer_id BIGINT REFERENCES users ON DELETE SET NULL;
ALTER TABLE expenses ADD COLUMN split JSONB;
"#;
