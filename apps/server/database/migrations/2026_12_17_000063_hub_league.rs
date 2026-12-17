use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Self-reported stats, household leagues and seasons at the Hub (#284).

ALTER TABLE hub_players ADD COLUMN share_stats BOOLEAN NOT NULL DEFAULT false;

-- Households of instances, by their id there, and their league division
-- (1 is the best).
CREATE TABLE hub_households (
    id          BIGSERIAL PRIMARY KEY,
    instance_id BIGINT    NOT NULL REFERENCES hub_instances ON DELETE CASCADE,
    local_id    BIGINT    NOT NULL,
    division    INTEGER   NOT NULL DEFAULT 5,
    UNIQUE (instance_id, local_id)
);

-- What a person did in a week (its Monday), as their instance says.
CREATE TABLE hub_stats (
    player_id     BIGINT  NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    week          TEXT    NOT NULL,
    tasks_done    INTEGER NOT NULL,
    meals_cooked  INTEGER NOT NULL,
    daily_quests  INTEGER NOT NULL,
    weekly_quests INTEGER NOT NULL,
    household_id  BIGINT  REFERENCES hub_households ON DELETE SET NULL,
    PRIMARY KEY (player_id, week)
);
CREATE INDEX hub_stats_week ON hub_stats (week, household_id);

-- Weeks whose league is closed, and how each household did.
CREATE TABLE hub_league_weeks (
    week      TEXT        PRIMARY KEY,
    closed_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE hub_league_results (
    week         TEXT    NOT NULL,
    household_id BIGINT  NOT NULL REFERENCES hub_households ON DELETE CASCADE,
    division     INTEGER NOT NULL,
    rank         INTEGER NOT NULL,
    points       INTEGER NOT NULL,
    moved        INTEGER NOT NULL,
    PRIMARY KEY (week, household_id)
);

-- Season points, each from one thing once (`source` and `ref`, such as a duel).
CREATE TABLE hub_season_log (
    player_id BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    season    TEXT        NOT NULL,
    source    TEXT        NOT NULL,
    ref       TEXT        NOT NULL,
    points    INTEGER     NOT NULL,
    at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (player_id, source, ref)
);
CREATE INDEX hub_season_log_season ON hub_season_log (season, player_id);

CREATE TABLE hub_season_claims (
    player_id BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    season    TEXT        NOT NULL,
    tier      INTEGER     NOT NULL,
    at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (player_id, season, tier)
);
"#;
