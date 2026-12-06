use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r#"-- Wishlists: the people gifts are collected for, and the wishes. Both are
-- personal or for a household, and follow the version scheme of `items`.

CREATE TABLE person_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO person_head (id, head) VALUES (1, 0);

CREATE TABLE wish_head (
    id   SMALLINT PRIMARY KEY CHECK (id = 1),
    head BIGINT   NOT NULL
);
INSERT INTO wish_head (id, head) VALUES (1, 0);

CREATE TABLE people (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    name         TEXT    NOT NULL,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX people_household ON people (household_id);
CREATE INDEX people_owner ON people (owner_id);

CREATE TABLE person_keys (
    user_id   BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key       UUID   NOT NULL,
    person_id BIGINT NOT NULL REFERENCES people ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);

CREATE TABLE wishes (
    id           BIGSERIAL PRIMARY KEY,
    owner_id     BIGINT  NOT NULL REFERENCES users ON DELETE CASCADE,
    household_id BIGINT  REFERENCES households ON DELETE CASCADE,
    -- Always of the same space as the wish; kept by the server.
    person_id    BIGINT  REFERENCES people ON DELETE CASCADE,
    title        TEXT    NOT NULL,
    note         TEXT,
    link         TEXT,
    got          BOOLEAN NOT NULL DEFAULT false,
    deleted      BOOLEAN NOT NULL DEFAULT false,
    version      BIGINT  NOT NULL UNIQUE
);
CREATE INDEX wishes_household ON wishes (household_id);
CREATE INDEX wishes_owner ON wishes (owner_id);
CREATE INDEX wishes_person ON wishes (person_id);

CREATE TABLE wish_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key     UUID   NOT NULL,
    wish_id BIGINT NOT NULL REFERENCES wishes ON DELETE CASCADE,
    PRIMARY KEY (user_id, key)
);
"#;
