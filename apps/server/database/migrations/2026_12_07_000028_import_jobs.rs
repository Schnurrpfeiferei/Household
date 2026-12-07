use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Background import jobs (#26), the same table for every kind of import. A job
-- is queued, picked up by a worker, and ends done or failed. A job that was
-- running when the server stopped is picked up again once its updated_at is
-- old enough; `attempts` stops one that keeps killing the server.

CREATE TABLE import_jobs (
    id         BIGSERIAL PRIMARY KEY,
    owner_id   BIGINT      NOT NULL REFERENCES users ON DELETE CASCADE,
    kind       TEXT        NOT NULL,
    input      JSONB       NOT NULL,
    status     TEXT        NOT NULL DEFAULT 'queued'
                           CHECK (status IN ('queued', 'running', 'done', 'failed')),
    step       TEXT        NOT NULL DEFAULT 'queued',
    failure    TEXT,
    draft      JSONB,
    attempts   INTEGER     NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX import_jobs_owner ON import_jobs (owner_id);
CREATE INDEX import_jobs_open ON import_jobs (status, id) WHERE status IN ('queued', 'running');
"#;
