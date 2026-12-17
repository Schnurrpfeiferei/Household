use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Async PvP at the Hub (#283).

-- The last team snapshot of each player that passed the checks. `team` is
-- JSON: [{species, level, bonus, stats}].
CREATE TABLE hub_teams (
    player_id             BIGINT      PRIMARY KEY REFERENCES hub_players ON DELETE CASCADE,
    team                  TEXT        NOT NULL,
    collection_experience BIGINT      NOT NULL,
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE hub_ratings (
    player_id BIGINT  PRIMARY KEY REFERENCES hub_players ON DELETE CASCADE,
    rating    INTEGER NOT NULL,
    wins      INTEGER NOT NULL DEFAULT 0,
    losses    INTEGER NOT NULL DEFAULT 0,
    draws     INTEGER NOT NULL DEFAULT 0
);

-- Every duel, from the attacker's side. `you` and `foe` are the fighters as
-- they started, `events` what happened; both JSON.
CREATE TABLE hub_duels (
    id              BIGSERIAL   PRIMARY KEY,
    attacker        BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    defender        BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    outcome         TEXT        NOT NULL,
    ranked          BOOLEAN     NOT NULL,
    attacker_change INTEGER     NOT NULL,
    defender_change INTEGER     NOT NULL,
    you             TEXT        NOT NULL,
    foe             TEXT        NOT NULL,
    events          TEXT        NOT NULL,
    at              TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX hub_duels_attacker ON hub_duels (attacker, at);
CREATE INDEX hub_duels_defender ON hub_duels (defender, at);

-- The instance's side: the species a person picked for their team, JSON.
ALTER TABLE online_people ADD COLUMN team TEXT NOT NULL DEFAULT '[]';
"#;
