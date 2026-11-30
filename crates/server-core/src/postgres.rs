use std::str::FromStr;

use async_trait::async_trait;
use protocol::{Channel, ChannelId, Message, MessageId, Sequenced, User, UserId, Uuid};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions, PgRow};
use sqlx::{AssertSqlSafe, Row};

use crate::store::{Inserted, NewMessage, Result, Store, StoreError};

/// Postgres-backed [`Store`]. The schema is in `migrations/`.
pub struct PostgresStore {
    pool: PgPool,
}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self {
        Self::Backend(error.to_string())
    }
}

/// Sequence numbers and ids are non-negative, so these casts are lossless.
fn to_db(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn from_db(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}

fn sequenced(row: &PgRow) -> std::result::Result<Sequenced, sqlx::Error> {
    let seq = from_db(row.try_get("seq")?);
    Ok(Sequenced {
        seq,
        msg: Message {
            id: MessageId(seq),
            channel: ChannelId(from_db(row.try_get("channel_id")?)),
            author: User {
                id: UserId(from_db(row.try_get("author_id")?)),
                name: row.try_get("author_name")?,
            },
            text: row.try_get("body")?,
            sent_at_ms: from_db(row.try_get("sent_at_ms")?),
            nonce: row.try_get("nonce")?,
        },
    })
}

fn all(rows: &[PgRow]) -> Result<Vec<Sequenced>> {
    Ok(rows
        .iter()
        .map(sequenced)
        .collect::<std::result::Result<_, _>>()?)
}

impl PostgresStore {
    /// Connects and applies pending migrations.
    pub async fn connect(url: &str) -> Result<Self> {
        Self::with_options(PgConnectOptions::from_str(url)?).await
    }

    /// Like [`connect`](Self::connect), keeping every table in `schema`, which
    /// is created if needed. Lets tests share one database.
    pub async fn connect_in_schema(url: &str, schema: &str) -> Result<Self> {
        let safe = !schema.is_empty()
            && schema
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !safe {
            return Err(StoreError::Backend("invalid schema name".into()));
        }
        let options = PgConnectOptions::from_str(url)?;
        let admin = PgPool::connect_with(options.clone()).await?;
        // `schema` was checked above to be a plain identifier.
        sqlx::query(AssertSqlSafe(format!(
            "CREATE SCHEMA IF NOT EXISTS {schema}"
        )))
        .execute(&admin)
        .await?;
        admin.close().await;
        Self::with_options(options.options([("search_path", schema)])).await
    }

    async fn with_options(options: PgConnectOptions) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect_with(options)
            .await?;
        sqlx::migrate!("../../migrations")
            .run(&pool)
            .await
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        Ok(Self { pool })
    }

    async fn channel_exists(&self, channel: ChannelId) -> Result<bool> {
        Ok(sqlx::query("SELECT 1 FROM channels WHERE id = $1")
            .bind(to_db(channel.0))
            .fetch_optional(&self.pool)
            .await?
            .is_some())
    }
}

#[async_trait]
impl Store for PostgresStore {
    async fn create_session(&self, username: &str, token_hash: &str) -> Result<User> {
        let mut tx = self.pool.begin().await?;
        // The no-op update makes RETURNING yield the existing row too.
        let row = sqlx::query(
            "INSERT INTO users (name) VALUES ($1)
             ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name
             RETURNING id, name",
        )
        .bind(username)
        .fetch_one(&mut *tx)
        .await?;
        let id: i64 = row.try_get("id")?;
        sqlx::query("INSERT INTO sessions (token_hash, user_id) VALUES ($1, $2)")
            .bind(token_hash)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(User {
            id: UserId(from_db(id)),
            name: row.try_get("name")?,
        })
    }

    async fn user_for_token(&self, token_hash: &str) -> Result<Option<User>> {
        let row = sqlx::query(
            "SELECT u.id, u.name FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| {
            Ok(User {
                id: UserId(from_db(row.try_get("id")?)),
                name: row.try_get("name")?,
            })
        })
        .transpose()
    }

    async fn channels(&self) -> Result<Vec<Channel>> {
        let rows = sqlx::query("SELECT id, name FROM channels ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        rows.iter()
            .map(|row| {
                Ok(Channel {
                    id: ChannelId(from_db(row.try_get("id")?)),
                    name: row.try_get("name")?,
                })
            })
            .collect()
    }

    async fn insert_message(&self, message: NewMessage) -> Result<Inserted> {
        let mut tx = self.pool.begin().await?;
        // Locks the row until commit, which serialises every insert.
        let head: i64 = sqlx::query("SELECT head FROM event_head WHERE id = 1 FOR UPDATE")
            .fetch_one(&mut *tx)
            .await?
            .try_get("head")?;

        let existing = sqlx::query(
            "SELECT m.seq, m.channel_id, m.author_id, u.name AS author_name,
                    m.nonce, m.body, m.sent_at_ms
             FROM messages m JOIN users u ON u.id = m.author_id
             WHERE m.author_id = $1 AND m.nonce = $2",
        )
        .bind(to_db(message.author.id.0))
        .bind(message.nonce)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(row) = existing {
            return Ok(Inserted::Duplicate(sequenced(&row)?));
        }

        let channel = sqlx::query("SELECT 1 FROM channels WHERE id = $1")
            .bind(to_db(message.channel.0))
            .fetch_optional(&mut *tx)
            .await?;
        if channel.is_none() {
            return Err(StoreError::UnknownChannel);
        }

        let seq = head + 1;
        sqlx::query("UPDATE event_head SET head = $1 WHERE id = 1")
            .bind(seq)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO messages (seq, channel_id, author_id, nonce, body, sent_at_ms)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(seq)
        .bind(to_db(message.channel.0))
        .bind(to_db(message.author.id.0))
        .bind::<Uuid>(message.nonce)
        .bind(&message.text)
        .bind(to_db(message.sent_at_ms))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;

        let seq = from_db(seq);
        Ok(Inserted::Created(Sequenced {
            seq,
            msg: Message {
                id: MessageId(seq),
                channel: message.channel,
                author: message.author,
                text: message.text,
                sent_at_ms: message.sent_at_ms,
                nonce: message.nonce,
            },
        }))
    }

    async fn head(&self) -> Result<u64> {
        let row = sqlx::query("SELECT head FROM event_head WHERE id = 1")
            .fetch_one(&self.pool)
            .await?;
        Ok(from_db(row.try_get("head")?))
    }

    async fn history(
        &self,
        channel: ChannelId,
        before: Option<u64>,
        limit: u32,
    ) -> Result<(Vec<Sequenced>, bool)> {
        if !self.channel_exists(channel).await? {
            return Err(StoreError::UnknownChannel);
        }
        // One extra row reveals whether older messages exist.
        let rows = sqlx::query(
            "SELECT m.seq, m.channel_id, m.author_id, u.name AS author_name,
                    m.nonce, m.body, m.sent_at_ms
             FROM messages m JOIN users u ON u.id = m.author_id
             WHERE m.channel_id = $1 AND m.seq < $2
             ORDER BY m.seq DESC LIMIT $3",
        )
        .bind(to_db(channel.0))
        .bind(before.map_or(i64::MAX, to_db))
        .bind(i64::from(limit) + 1)
        .fetch_all(&self.pool)
        .await?;
        let mut page = all(&rows)?;
        let has_more = page.len() > limit as usize;
        page.truncate(limit as usize);
        page.reverse();
        Ok((page, has_more))
    }

    async fn events_after(&self, after: u64, limit: u32) -> Result<Vec<Sequenced>> {
        let rows = sqlx::query(
            "SELECT m.seq, m.channel_id, m.author_id, u.name AS author_name,
                    m.nonce, m.body, m.sent_at_ms
             FROM messages m JOIN users u ON u.id = m.author_id
             WHERE m.seq > $1
             ORDER BY m.seq LIMIT $2",
        )
        .bind(to_db(after))
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await?;
        all(&rows)
    }
}
