use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Weekly quests (#251) live next to the daily ones. A weekly quest's day is
-- the Monday its week starts on (weeks run Monday to Sunday, UTC); its keys
-- never meet those of a daily quest. Every quest stored so far is a daily one.
ALTER TABLE quests ADD COLUMN period TEXT NOT NULL DEFAULT 'day';
"#;
