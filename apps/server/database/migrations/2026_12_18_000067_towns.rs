use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Towns (#314). The catalog of decorations lives in code
-- (`crates/game/src/town.rs`), so this table holds keys only.

-- One town per person, stored the first time they change it; until then the
-- starter town is shown. `pieces` is JSON: [{piece, x, z, turn}].
CREATE TABLE towns (
    user_id    BIGINT      PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    pieces     TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
"#;
