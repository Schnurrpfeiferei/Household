# Architecture: React Native app and a Rust server

Date: 2026-12-06 (replaces the 2026-11-30 design with a shared Rust core and
native shells; see decision "React Native frontend" in `DECISIONS.md`)

## Summary

One React Native app (Expo, TypeScript) for iOS and Android talks to a Rust
server (Laravel for Rust on axum, Postgres) over a REST API. All client logic is
TypeScript in the app; Rust is only the backend. Both sides agree on the wire
format through the server's `protocol` module (Rust types) and the app's own TypeScript
types; there is no generated code between them.

```text
 iOS and Android: React Native (Expo, TypeScript)
   screens -> Hub (offline engine, five collections) -> REST client
                                  |
                                  |  JSON over HTTP, Bearer token
                                  v
 Server: Laravel for Rust (axum), Postgres      <- src/protocol (wire types)
```

## Goals and non-goals

Goals

- Fast iteration on the UI: one TypeScript codebase for both phones.
- The server stays Rust, and the wire types stay in one Rust crate.
- Everything useful works offline: changes wait in a queue on the device.

Non-goals

- Desktop and web clients (they were removed in #76; the server keeps its own
  Inertia pages: the admin dashboard, #134).
- Pixel-identical screens on both platforms.
- Push notifications, end-to-end encryption.

## Repository layout

```text
Cargo.toml              workspace: server, xtask
apps/server/            Laravel for Rust application (REST, services, repositories, migrations)
apps/mobile/            React Native app
apps/server/src/protocol/ request and response types, versions, error codes
xtask/                  cargo xtask ci | mobile
```

## The mobile app

- `src/api`: the REST client (token, errors mapped to text keys).
- `src/offline`: a generic `Collection` (server records by id, an ordered queue
  of changes made offline, aliases from a local key to the server's id, newer
  `version` wins, deleted records kept but hidden) and `CollectionSync`, which
  loads, persists and sends it. Tasks, notes, contacts, calendar entries and
  inventory items are all collections with their own `Definition`.
- `src/features`: validators and queries for each feature, pure functions with
  unit tests.
- `src/data/hub.tsx`: owns the five collections, the profile and households,
  retries every 30 seconds and when the app returns to the foreground.
- `src/nav.ts`, `src/shell`, `src/Home.tsx`: the app's own navigation (#151): four tabs (Today,
  Kitchen, Money, World) around the Add button, each with its own stack of routes; the avatar
  menu holds the space switch, Library, Calendar, Routines, All tasks, Avatar and Settings.
  `RouteHost` draws each route's header (back, avatar, title, space chip), its search and
  filters, and its bottom actions. See `docs/DESIGN.md`.
- `src/screens`, `src/ui`: React Native screens and the Kiesel kit (tokens, fonts, components);
  `screens/recipes` and `screens/money` hold the screens of those areas, one per job.
- `src/world`: the walkable village of the World tab (three.js through `@react-three/fiber`
  on the web, a still version on phones). See `docs/design/WORLD.md`.
- `src/i18n`: i18next with one JSON file per language.

Logic, validation and sync live in `offline` and `features`, not in screens.

## Protocol and server

- Records carry a `version`; a client asks for what changed since the last one
  it has (`?since=`).
- Creates carry a client key, so a retry after a lost reply creates nothing
  twice.
- The client sends a protocol version when it checks its session, because old
  builds stay in use for months. Protocol changes are additive; a breaking one
  raises `PROTOCOL_VERSION`.
- REST only. The app asks what changed; there is no realtime channel.
- Imports (#26) are background jobs: the app asks for one, polls it, and gets a
  draft to review. Jobs are rows in Postgres that a tick of the server runs, so
  they survive a restart. The server loads pages through a guarded fetcher and
  asks an OpenAI compatible AI only where a page's own data is not enough; the
  AI and its key are the admin's to set and stay server side.
- Postgres is the only database, with migrations written as Rust files in
  `apps/server/database/migrations`.

## Build and CI

- Rust: `cargo xtask ci` (rules, format, clippy, tests; the server tests need
  `TEST_DATABASE_URL`).
- App: `cargo xtask mobile` or `bun run --cwd apps/mobile check` (type check,
  translations, unit tests).

## Risks

| Risk | Mitigation |
| --- | --- |
| Wire types exist twice (Rust and TypeScript) and can drift | Keep the app's types next to the client and extend the API additively; add a contract test when it hurts |
| Offline logic is easy to get subtly wrong | The engine is generic and tested against a fake server |
| Never run on a device yet | Run it on an emulator and a phone before relying on it |
