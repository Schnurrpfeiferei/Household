use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"CREATE TABLE users (
    id   BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

-- Only a SHA-256 hash of each session token is stored.
CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE channels (
    id   BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

INSERT INTO channels (name) VALUES ('general'), ('random');

-- The last sequence number assigned. Locking this row orders all inserts and,
-- unlike a sequence, leaves no gaps when a transaction rolls back.
CREATE TABLE event_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);

INSERT INTO event_head (id, head) VALUES (1, 0);

CREATE TABLE messages (
    seq        BIGINT PRIMARY KEY,
    channel_id BIGINT NOT NULL REFERENCES channels (id),
    author_id  BIGINT NOT NULL REFERENCES users (id),
    nonce      UUID   NOT NULL,
    body       TEXT   NOT NULL,
    sent_at_ms BIGINT NOT NULL,
    UNIQUE (author_id, nonce)
);

CREATE INDEX messages_channel_seq ON messages (channel_id, seq);
"#;
