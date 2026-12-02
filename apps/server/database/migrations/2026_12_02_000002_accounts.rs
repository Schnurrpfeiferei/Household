use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Real accounts. Rows from the name-only sign-in keep their messages but have no
-- email or password, so nobody can sign in to them any more, and their sessions
-- are expired.
ALTER TABLE users
    ADD COLUMN email         TEXT,
    ADD COLUMN password_hash TEXT,
    ADD COLUMN is_admin      BOOLEAN NOT NULL DEFAULT false,
    DROP CONSTRAINT users_name_key;

-- Emails are stored lower-case.
CREATE UNIQUE INDEX users_email ON users (email) WHERE email IS NOT NULL;
-- At most one admin, however many registrations run at once.
CREATE UNIQUE INDEX users_one_admin ON users (is_admin) WHERE is_admin;

-- Existing sessions are expired; new ones carry their own expiry.
ALTER TABLE sessions ADD COLUMN expires_at TIMESTAMPTZ NOT NULL DEFAULT now();
CREATE INDEX sessions_user ON sessions (user_id);

-- Settings only the admin may read or change. `registration` is `open` or
-- `invite`; a missing row means `invite`.
CREATE TABLE server_settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
"#;
