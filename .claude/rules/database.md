---
paths:
  - "apps/server/database/**"
  - "apps/server/src/repositories/**"
  - "apps/server/src/services/**"
---

# Database

Postgres through Laravel for Rust's database layer. The migrations are Rust files
in `apps/server/database/migrations`, built into the binary and run by
`server migrate --force` (the container image runs it at start).

- A schema change is a new file there, named by `make:migration` or as
  `YYYY_MM_DD_NNNNNN_short_name.rs` after the last one. Never edit one that has
  run on a shared database. Migrations only go forward.
- A migration that would delete or rewrite existing data needs the operator's
  approval first.
- A storage change is tested in `apps/server/tests/behaviour.rs`.
- Run `cargo test -p server` with `TEST_DATABASE_URL` pointing at a Postgres role
  that may create databases. Without it the tests fail to start, so a passing
  run always ran on Postgres.
- Queries go through `laravel::db`, so that they join the transaction every test
  runs in. Do not open a pool of your own.
