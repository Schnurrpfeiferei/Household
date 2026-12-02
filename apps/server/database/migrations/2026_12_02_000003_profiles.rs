use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- A person's profile. Everything but the handle is private to its owner.
-- Existing accounts get empty profiles and are asked to fill them in.
ALTER TABLE users
    ADD COLUMN handle        TEXT CHECK (handle ~ '^[a-z0-9_]{3,30}$'),
    ADD COLUMN first_name    TEXT,
    ADD COLUMN middle_name   TEXT,
    ADD COLUMN surname       TEXT,
    ADD COLUMN birthday      DATE,
    ADD COLUMN language      TEXT,
    ADD COLUMN format_locale TEXT,
    ADD COLUMN currency      TEXT,
    ADD COLUMN first_weekday TEXT;

-- Handles are stored lower-case, so this also separates spellings in capitals.
CREATE UNIQUE INDEX users_handle ON users (handle);

-- What other people see. The old `name` column of an account with an email
-- came from that email, so it is never shown again. Rows from the name-only
-- sign-in chose their name themselves and keep it on their messages.
ALTER TABLE users
    ADD COLUMN public_name TEXT NOT NULL GENERATED ALWAYS AS
        (coalesce(handle, CASE WHEN email IS NULL THEN name ELSE '' END)) STORED;

CREATE SEQUENCE profile_picture_version;

CREATE TABLE profile_pictures (
    user_id BIGINT PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    data    BYTEA  NOT NULL,
    version BIGINT NOT NULL
);
"#;
