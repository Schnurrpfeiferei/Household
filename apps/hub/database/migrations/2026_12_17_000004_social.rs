use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Friends, visits, likes, gifts and trades at the Hub (#285).

CREATE TABLE hub_friend_requests (
    from_player BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    to_player   BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (from_player, to_player)
);

-- Both directions are stored, so a friend list is one lookup.
CREATE TABLE hub_friends (
    player_id BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    friend_id BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    PRIMARY KEY (player_id, friend_id)
);

-- What friends see: the house layout and the creatures, JSON.
CREATE TABLE hub_showcases (
    player_id  BIGINT      PRIMARY KEY REFERENCES hub_players ON DELETE CASCADE,
    house      TEXT        NOT NULL,
    creatures  TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE hub_likes (
    from_player BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    to_player   BIGINT NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    day         TEXT   NOT NULL,
    PRIMARY KEY (from_player, to_player, day)
);

CREATE TABLE hub_gifts (
    id          BIGSERIAL   PRIMARY KEY,
    from_player BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    to_player   BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    item        TEXT        NOT NULL,
    count       INTEGER     NOT NULL,
    at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    claimed_at  TIMESTAMPTZ
);

CREATE INDEX hub_gifts_to ON hub_gifts (to_player, claimed_at);

-- `give` and `want` are JSON: {kind, key, count}.
CREATE TABLE hub_trades (
    id          BIGSERIAL   PRIMARY KEY,
    from_player BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    to_player   BIGINT      NOT NULL REFERENCES hub_players ON DELETE CASCADE,
    give        TEXT        NOT NULL,
    want        TEXT        NOT NULL,
    status      TEXT        NOT NULL DEFAULT 'open',
    -- The offerer took what the trade gives back.
    claimed     BOOLEAN     NOT NULL DEFAULT false,
    at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX hub_trades_players ON hub_trades (from_player, to_player);
"#;
