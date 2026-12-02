use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Households and their members. Everything about a household goes with it.
CREATE TABLE households (
    id         BIGSERIAL   PRIMARY KEY,
    name       TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE household_members (
    household_id BIGINT  NOT NULL REFERENCES households ON DELETE CASCADE,
    user_id      BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    is_owner     BOOLEAN NOT NULL,
    -- Orders members by when they joined, without relying on clocks.
    joined       BIGSERIAL,
    PRIMARY KEY (household_id, user_id)
);

CREATE INDEX household_members_user ON household_members (user_id);

-- Invite links into a household, kept like the server's invites: only a hash of
-- a token, and rows that no longer work stay so that their links can say why.
CREATE TABLE household_invites (
    id           BIGSERIAL   PRIMARY KEY,
    household_id BIGINT      NOT NULL REFERENCES households ON DELETE CASCADE,
    token_hash   TEXT        NOT NULL UNIQUE,
    created_by   BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    created_at   TIMESTAMPTZ NOT NULL,
    expires_at   TIMESTAMPTZ NOT NULL,
    used_by      BIGINT      REFERENCES users ON DELETE SET NULL,
    used_at      TIMESTAMPTZ,
    cancelled_at TIMESTAMPTZ
);

CREATE INDEX household_invites_household ON household_invites (household_id);
"#;
