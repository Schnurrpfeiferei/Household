use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Levels for the creatures a person owns (#119). The level and the experience
-- towards the next level are kept per person and species; the stats are not
-- stored, the server works them out from the species and the level. Creatures
-- owned before this change start at level 1 with no experience and keep their
-- counts. Which element a species has lives in the catalog in code.
ALTER TABLE creatures
    ADD COLUMN level      INTEGER NOT NULL DEFAULT 1,
    ADD COLUMN experience INTEGER NOT NULL DEFAULT 0;

-- What opening a chest did to its species, kept so that opening it again shows
-- the same and gives no experience twice.
ALTER TABLE chests
    ADD COLUMN xp_gained     INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN levels_gained INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN level_after   INTEGER NOT NULL DEFAULT 1;

-- The creature that gets the experience of daily play: at most one per person,
-- and one the person owns.
CREATE TABLE companions (
    user_id BIGINT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    species TEXT   NOT NULL,
    FOREIGN KEY (user_id, species) REFERENCES creatures (user_id, species)
);
"#;
