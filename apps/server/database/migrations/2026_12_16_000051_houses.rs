use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Houses (#257). The furniture catalog, wallpapers and floors live in code
-- (`src/house.rs`), so these tables hold keys only.

-- One room per person, made the first time the house is read, furnished with
-- the starter pieces. `pieces` is JSON: [{piece, x, z, turn}].
CREATE TABLE houses (
    user_id    BIGINT      PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    wallpaper  TEXT        NOT NULL,
    floor      TEXT        NOT NULL,
    pieces     TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Furniture a person owns, placed or not.
CREATE TABLE house_furniture (
    user_id BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    piece   TEXT    NOT NULL,
    count   INTEGER NOT NULL CHECK (count >= 0),
    PRIMARY KEY (user_id, piece)
);
"#;
