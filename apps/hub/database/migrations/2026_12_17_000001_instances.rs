use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The Hub (#281): the instances that registered, moved from the server into
-- the Hub's own database (#299).

-- Instances that registered. A domain registers once; a new key for it waits
-- in `pending_key` until it passes the domain check.
CREATE TABLE hub_instances (
    id          BIGSERIAL   PRIMARY KEY,
    domain      TEXT        NOT NULL UNIQUE,
    email       TEXT        NOT NULL,
    name        TEXT        NOT NULL,
    public_key  TEXT,
    pending_key TEXT,
    challenge   TEXT        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    verified_at TIMESTAMPTZ,
    banned_at   TIMESTAMPTZ,
    ban_reason  TEXT,
    flags       INTEGER     NOT NULL DEFAULT 0,
    -- When ranked play opens: the domain check plus the probation, or earlier
    -- if the admin ends the probation.
    ranked_from TIMESTAMPTZ
);
CREATE INDEX hub_instances_email ON hub_instances (email);

-- Nonces of signed calls, kept for longer than a call's time may be off, so
-- that a call cannot be sent twice.
CREATE TABLE hub_nonces (
    instance_id BIGINT      NOT NULL REFERENCES hub_instances ON DELETE CASCADE,
    nonce       TEXT        NOT NULL,
    seen_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (instance_id, nonce)
);

-- Data of an instance that failed a plausibility check.
CREATE TABLE hub_flags (
    id          BIGSERIAL   PRIMARY KEY,
    instance_id BIGINT      NOT NULL REFERENCES hub_instances ON DELETE CASCADE,
    reason      TEXT        NOT NULL,
    at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- People of instances who opted in. `local_user` is their id
-- on the instance; the Hub knows nothing else about them but the name.
CREATE TABLE hub_players (
    id          BIGSERIAL   PRIMARY KEY,
    instance_id BIGINT      NOT NULL REFERENCES hub_instances ON DELETE CASCADE,
    local_user  BIGINT      NOT NULL,
    name        TEXT        NOT NULL,
    friend_code TEXT        NOT NULL UNIQUE,
    share_stats BOOLEAN     NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (instance_id, local_user)
);
"#;
