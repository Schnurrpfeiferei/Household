use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The world's pocket (#255). Which items exist and which spot gives them
-- lives in the catalog in code (`src/world.rs`), so these tables hold keys only.

-- What a person found, with a count.
CREATE TABLE world_pocket (
    user_id BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    item    TEXT    NOT NULL,
    count   INTEGER NOT NULL CHECK (count >= 0),
    PRIMARY KEY (user_id, item)
);

-- The spots a person used each day: a spot gives once a day.
CREATE TABLE world_gathered (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    day     DATE   NOT NULL,
    spot    TEXT   NOT NULL,
    item    TEXT   NOT NULL,
    PRIMARY KEY (user_id, day, spot)
);
"#;
