# Architecture: React Native app and a Rust server

Date: 2026-12-06 (replaces the 2026-11-30 design with a shared Rust core and
native shells; see decision "React Native frontend" in `DECISIONS.md`)

## Summary

One React Native app (Expo, TypeScript) for iOS and Android talks to a Rust
server (Laravel for Rust on axum, Postgres) over a REST API. All client logic is
TypeScript in the app; Rust is only the backend. Both sides agree on the wire
format through the `protocol` crate (Rust types) and the app's own TypeScript
types; there is no generated code between them.

```text
 iOS and Android: React Native (Expo, TypeScript)
   screens -> Hub (offline engine, five collections) -> REST client
                                  |
                                  |  JSON over HTTP, Bearer token
                                  v
 Server: Laravel for Rust (axum), Postgres      <- crates/protocol (wire types)
```

## Goals and non-goals

Goals

- Fast iteration on the UI: one TypeScript codebase for both phones.
- The server stays Rust, and the wire types stay in one Rust crate.
- Everything useful works offline: changes wait in a queue on the device.

Non-goals

- Desktop and web clients (they were removed in #76; the server keeps its own
  Inertia pages for the admin and invite links).
- Pixel-identical screens on both platforms.
- Push notifications, end-to-end encryption.

## Repository layout

```text
Cargo.toml              workspace: protocol, server, xtask
crates/protocol/        request and response types, versions, error codes
apps/server/            Laravel for Rust application (REST, services, repositories, migrations)
apps/mobile/            React Native app
design/                 design tokens and fonts (not used yet)
xtask/                  cargo xtask ci | rules | mobile
```

`protocol` depends only on `serde` and `uuid`, and no portable crate may depend
on an async runtime (`cargo xtask rules`).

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
- `src/screens`, `src/ui`: React Native screens and a small kit.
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
- Postgres is the only database, with migrations written as Rust files in
  `apps/server/database/migrations`.

## Build and CI

- Rust: `cargo xtask ci` (rules, format, clippy, tests; the server tests need
  `TEST_DATABASE_URL`).
- App: `cargo xtask mobile` or `npm --prefix apps/mobile run check` (type check,
  translations, unit tests).

## Risks

| Risk | Mitigation |
| --- | --- |
| Wire types exist twice (Rust and TypeScript) and can drift | Keep the app's types next to the client and extend the API additively; add a contract test when it hurts |
| Offline logic is easy to get subtly wrong | The engine is generic and tested against a fake server |
| Never run on a device yet | Run it on an emulator and a phone before relying on it |
