use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The colour of the avatar's underwear, a third free colour next to skin and
-- hair: a hex value from the manifest. Avatars that exist already get the
-- first option, white, which is what everybody wore before.
ALTER TABLE avatars ADD COLUMN underwear_color TEXT NOT NULL DEFAULT '#F2F2EE';
"#;
