use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Connecting to a Hub (#282). The instance side: one connection at most,
-- and the people who opted in. The signing key is a secret in server_secrets.

CREATE TABLE online_connection (
    id           SMALLINT    PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    -- Empty when the server is its own Hub.
    url          TEXT        NOT NULL,
    instance_id  BIGINT      NOT NULL,
    challenge    TEXT        NOT NULL,
    connected_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE online_people (
    user_id     BIGINT      PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    public_name TEXT        NOT NULL,
    share_stats BOOLEAN     NOT NULL DEFAULT false,
    hub_player  BIGINT      NOT NULL,
    friend_code TEXT        NOT NULL,
    joined_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- The Hub's side: people of instances who opted in. `local_user` is their id
-- on the instance; the Hub knows nothing else about them but the name.
CREATE TABLE hub_players (
    id          BIGSERIAL   PRIMARY KEY,
    instance_id BIGINT      NOT NULL REFERENCES hub_instances ON DELETE CASCADE,
    local_user  BIGINT      NOT NULL,
    name        TEXT        NOT NULL,
    friend_code TEXT        NOT NULL UNIQUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (instance_id, local_user)
);
"#;
