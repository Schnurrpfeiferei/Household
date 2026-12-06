use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- A shopping item can be moved to a shop (a supermarket chain): the app knows
-- the chains, the server keeps only the identifier.
ALTER TABLE shopping_items ADD COLUMN shop TEXT;
"#;
