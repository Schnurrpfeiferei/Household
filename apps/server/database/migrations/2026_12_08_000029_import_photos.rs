use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- A photo to read (#27) waits in the job until the job ends; the job then
-- clears it, so no picture stays in the database.

ALTER TABLE import_jobs ADD COLUMN payload BYTEA;
"#;
