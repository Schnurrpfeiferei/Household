use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Whether amounts in recipes are shown in metric or imperial units. Null
-- follows the device.
ALTER TABLE users ADD COLUMN unit_system TEXT CHECK (unit_system IN ('metric', 'imperial'));
"#;
