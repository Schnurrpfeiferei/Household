use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Daily quests, the chests they earn and the creatures chests drop. All of it
-- is written by the server alone. Days are UTC calendar days written YYYY-MM-DD.
-- The catalog (which quests, chests and creatures exist) lives in code, so
-- these tables hold keys only.

CREATE TABLE quests (
    id       BIGSERIAL PRIMARY KEY,
    user_id  BIGINT   NOT NULL REFERENCES users ON DELETE CASCADE,
    day      TEXT     NOT NULL,
    key      TEXT     NOT NULL,
    kind     TEXT     NOT NULL,
    goal     INTEGER  NOT NULL,
    progress INTEGER  NOT NULL DEFAULT 0,
    chest    TEXT     NOT NULL,
    UNIQUE (user_id, day, key)
);

-- What counted towards a quest. One thing counts once per kind and day, so a
-- retried request or a task ticked off twice does not advance a quest twice.
CREATE TABLE quest_events (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    day     TEXT   NOT NULL,
    kind    TEXT   NOT NULL,
    ref     BIGINT NOT NULL,
    PRIMARY KEY (user_id, day, kind, ref)
);

CREATE TABLE chests (
    id          BIGSERIAL PRIMARY KEY,
    user_id     BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    key         TEXT        NOT NULL,
    -- A quest gives one chest at most.
    quest_id    BIGINT      UNIQUE REFERENCES quests ON DELETE SET NULL,
    earned_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    opened_at   TIMESTAMPTZ,
    -- What the chest gave, kept so that opening it again shows the same.
    species     TEXT,
    rarity      TEXT,
    was_new     BOOLEAN
);
CREATE INDEX chests_user ON chests (user_id, id);

CREATE TABLE creatures (
    user_id   BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    species   TEXT        NOT NULL,
    rarity    TEXT        NOT NULL,
    count     INTEGER     NOT NULL,
    first_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, species)
);
"#;
