use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The Hub (#281). Only a server with HUB_ENABLED writes these tables; on any
-- other server they stay empty.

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
    -- The Hub itself, registered as an instance of its own: never on probation.
    local       BOOLEAN     NOT NULL DEFAULT false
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
"#;
