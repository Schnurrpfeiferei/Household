---
paths:
  - "migrations/**"
  - "crates/server-core/**"
---

# Database

Postgres through sqlx. The server applies `migrations/` at start.

- A schema change is a new file, `migrations/NNNN_short_name.sql`, with the next
  number. Never edit one that has run on a shared database.
- A migration that would delete or rewrite existing data needs the operator's
  approval first.
- A storage change covers both stores, `memory.rs` and `postgres.rs`, and tests
  the behaviour in the shared suite, `crates/server-core/tests/store.rs`.
- Run `cargo test -p server-core -p server` with `TEST_DATABASE_URL` pointing at
  a disposable database. Without it the Postgres store test passes without doing
  anything: say Postgres is unverified.
