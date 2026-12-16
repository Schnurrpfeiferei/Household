use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Creature battles and dungeons (#259). Which dungeons exist and what is on
-- their floors lives in the catalog in code, so these tables hold keys only.

-- How far a person got in each dungeon: floors are cleared in order.
CREATE TABLE dungeon_progress (
    user_id BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    dungeon TEXT    NOT NULL,
    cleared INTEGER NOT NULL CHECK (cleared >= 0),
    PRIMARY KEY (user_id, dungeon)
);

-- A battle and its whole state (JSON of `battle::BattleState`), with the events
-- of the last turn so that a repeated turn request gets the same answer.
CREATE TABLE battles (
    id          BIGSERIAL PRIMARY KEY,
    user_id     BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    kind        TEXT        NOT NULL,
    dungeon     TEXT        NOT NULL,
    floor       INTEGER     NOT NULL,
    turn        INTEGER     NOT NULL DEFAULT 0,
    state       TEXT        NOT NULL,
    events      TEXT        NOT NULL DEFAULT '[]',
    outcome     TEXT,
    reward      BIGINT      REFERENCES chests ON DELETE SET NULL,
    started_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    ended_at    TIMESTAMPTZ
);
CREATE INDEX battles_user ON battles (user_id, id);
-- One unfinished battle per person.
CREATE UNIQUE INDEX battles_open ON battles (user_id) WHERE outcome IS NULL;
"#;
