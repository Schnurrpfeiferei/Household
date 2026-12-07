use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Secret server settings, such as the AI provider key. Kept apart from
-- server_settings, so that no query over ordinary settings can reach one. The
-- value is encrypted by the server with SECRETS_KEY; the database never holds
-- a secret in the clear.

CREATE TABLE server_secrets (
    name       TEXT PRIMARY KEY,
    ciphertext TEXT        NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
"#;
