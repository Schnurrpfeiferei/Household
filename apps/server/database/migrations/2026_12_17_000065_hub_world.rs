use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Global events, the ghost raid and the recipe exchange (#286).

-- `reward` is JSON: {kind, key}.
CREATE TABLE hub_events (
    id         BIGSERIAL   PRIMARY KEY,
    title      TEXT        NOT NULL,
    metric     TEXT        NOT NULL,
    goal       BIGINT      NOT NULL,
    starts_on  TEXT        NOT NULL,
    ends_on    TEXT        NOT NULL,
    reward     TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE hub_event_claims (
    event_id  BIGINT NOT NULL REFERENCES hub_events ON DELETE CASCADE,
    player_id BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    PRIMARY KEY (event_id, player_id)
);

CREATE TABLE hub_raids (
    id         BIGSERIAL   PRIMARY KEY,
    title      TEXT        NOT NULL,
    species    TEXT        NOT NULL,
    level      INTEGER     NOT NULL,
    health     BIGINT      NOT NULL,
    remaining  BIGINT      NOT NULL,
    starts_on  TEXT        NOT NULL,
    ends_on    TEXT        NOT NULL,
    reward     TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One hit a player and UTC day.
CREATE TABLE hub_raid_hits (
    raid_id   BIGINT NOT NULL REFERENCES hub_raids ON DELETE CASCADE,
    player_id BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    day       TEXT   NOT NULL,
    damage    BIGINT NOT NULL,
    PRIMARY KEY (raid_id, player_id, day)
);

CREATE TABLE hub_raid_claims (
    raid_id   BIGINT NOT NULL REFERENCES hub_raids ON DELETE CASCADE,
    player_id BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    PRIMARY KEY (raid_id, player_id)
);

-- `recipe` is the recipe's fields as JSON; `tags` a JSON list.
CREATE TABLE hub_recipes (
    id        BIGSERIAL   PRIMARY KEY,
    player_id BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    title     TEXT        NOT NULL,
    tags      TEXT        NOT NULL,
    recipe    TEXT        NOT NULL,
    cooks     INTEGER     NOT NULL DEFAULT 0,
    at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX hub_recipes_player ON hub_recipes (player_id, at);

CREATE TABLE hub_recipe_cooks (
    recipe_id BIGINT NOT NULL REFERENCES hub_recipes ON DELETE CASCADE,
    player_id BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    PRIMARY KEY (recipe_id, player_id)
);

-- On an instance: which of a person's recipes are copies of shared ones, so
-- cooking one tells the Hub.
CREATE TABLE online_recipe_copies (
    recipe_id  BIGINT PRIMARY KEY REFERENCES recipes ON DELETE CASCADE,
    user_id    BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    hub_recipe BIGINT NOT NULL
);
"#;
