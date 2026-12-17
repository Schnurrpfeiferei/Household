# Rules for agents in Schnurrpfeiferei repositories

Source: the Schnurrpfeiferei template. Rules above `## This repository

Household is an open-source, self-hostable household management app (recipes,
cooking, money, home and life), built from the Schnurrpfeiferei template. The
frontend is one React Native app (Expo, TypeScript) for iOS and Android; the
backend is Rust (an axum server). Rules 9, 10, 11 and 13 above describe the
template's Rust core and shells; here they apply as follows: client logic
(state, validation, sync, retries) lives in `apps/mobile/src/{api,offline,
features,data}`, not in screens; React Native and TypeScript are this
repository's frontend (see `docs/DECISIONS.md`); Rust is for the server only.
Nothing is deployed.

### Layout

- `apps/server`: the Laravel for Rust application, laid out as
  `laravel new` makes it (`src/protocol` for the wire types of the REST API, `src/routes`, `src/http`, `src/config`,
  `database/migrations`, `resources/` for its Inertia and React frontend), with
  its services and repositories inside it. The REST API is for the app; the
  Inertia pages are the server's own and are not an app.
- `apps/hub`: the Hub, a Laravel for Rust application of its own made with
  `laravel new hub --rust`, on its own database (`household_hub`), with its
  admin dashboard in `resources/`.
- `apps/`: `server`, `hub`, `mobile`.
- `crates/`: `game` (game rules and their wire types) and `hub-protocol` (the
  Hub's wire types and call signing), shared by the Rust apps. The server
  re-exports them under its own `protocol` and crate paths.
- `xtask/`: `cargo xtask ci`, `rules` and `mobile`.
- Docs: `README.md` (how to run, what is verified),
  `docs/ARCHITECTURE.md` (design), `docs/DECISIONS.md` (choices and deviations).
  Private plans may live in `plan/`.

### Conventions

- Branches are named `feature/`, `bugfix/`, `hotfix/`, `refactor/`, `docs/`,
  `test/` or `chore/`. PRs are squash-merged, so the title is the commit message.
- Commit messages and PR titles follow Conventional Commits
  (`.claude/skills/commit/SKILL.md`).
- A feature goes server (wire types in `src/protocol`, then services and
  routes), then the app with tests. Shared API changes
  keep the app's TypeScript types in step.
- Visible text lives only in `apps/mobile/src/i18n/locales/*.json`, in all five
  languages; screens look it up by key with i18next. See `docs/TRANSLATIONS.md`.
- The protocol version is `PROTOCOL_VERSION` in `apps/server/src/protocol/mod.rs`.
  Raise `MIN_PROTOCOL_VERSION` only to cut old clients off.
- Postgres is the only database, self-hosted installs included. Do not add
  SQLite or another database. The in-memory store is for development and tests.
- No Rust module may use `unsafe`.
- Update `README.md` when run steps or verification status change. Add a
  `docs/DECISIONS.md` entry for a choice someone would otherwise question or undo,
  including any departure from the architecture.

### Agent skills and rules

Plain Markdown that any agent can read.

- Skills in `.claude/skills/`, used on demand: `commit`, `create-ticket`,
  `implement-ticket`, `review`, `compliance`, `security`, `blast-radius`,
  `docs-writer`. Only `commit` applies to every change.
- Path rules in `.claude/rules/`: read the one whose `paths` match your change
  (`database.md`, `server-tests.md`).

### Checks

For Rust code changes: `cargo xtask ci` (dependency rules, format, clippy,
tests). Documentation-only changes need none. Also, when they apply:

- `apps/mobile`: `bun install --cwd apps/mobile` once, then
  `cargo xtask mobile` (type check, translations, unit tests)
- `apps/server` (services, repositories, routes, migrations):
  `cargo test -p server` with `TEST_DATABASE_URL` set to a Postgres role that
  may create databases
- `apps/hub`: `cargo test -p hub` with `TEST_DATABASE_URL` (or
  `TEST_HUB_DATABASE_URL`); its frontend like the server's, with
  `npm --prefix apps/hub`
- `apps/server/resources` (its frontend): `npm --prefix apps/server install`
  once, then `npm --prefix apps/server run check`, `run types:check` and
  `run build`
- Anything visible: run the app and look at it
