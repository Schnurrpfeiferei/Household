use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- The admin dashboard (#134): when an account was made, when it was last seen,
-- and whether the admin banned it. Accounts that exist already count as made
-- when this migration ran, which the server cannot know better.
ALTER TABLE users
    ADD COLUMN created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    ADD COLUMN last_seen_at TIMESTAMPTZ,
    ADD COLUMN banned_at    TIMESTAMPTZ;

-- Which accounts were active on which day, for the dashboard's charts. One row
-- per account and day, so it grows by at most the number of accounts a day.
CREATE TABLE user_activity (
    day     DATE   NOT NULL,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    PRIMARY KEY (day, user_id)
);
"#;
