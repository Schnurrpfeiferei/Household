# Household

An open-source, self-hostable app to run a household: recipes, cooking, money,
home and life. One Rust core holds logic, state and networking, with thin UI
shells for desktop (GPUI), iOS (SwiftUI), Android (Jetpack Compose) and the web
(TypeScript over wasm), and an axum server sharing the wire types.

**Early days:** people can form [households](#households) and keep a shared
to-do list, [contact list](#contacts), [home inventory](#home-inventory), [notes](#notes) and [calendar](#shared-calendar) that work [offline](#to-do-tasks), on
the web and desktop apps (the Android and iOS apps do not show them yet). Every app has the Kiesel design,
sign-in, the four areas (Today, Kitchen, Money, Home), a light or dark
appearance, and English,
German, Spanish, French and Italian ([translations](docs/TRANSLATIONS.md)). The
web app also has an [admin page](#admin-page). The server and core still contain
the template's chat, which no app shows. The server is a
[Laravel for Rust](https://laravel.com/rust) application with a REST API only;
the apps ask it for what changed every 20 seconds instead of holding a
connection open.

The design is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), choices and
deviations in [docs/DECISIONS.md](docs/DECISIONS.md), rules for agents in
[AGENTS.md](AGENTS.md).

> Accounts have an email and a password. The first account to register is the
> admin and decides whether others may join (open or by invitation). The server
> speaks plain HTTP: put HTTPS in front of it before exposing it.

## To-do tasks

Home lists the current space's tasks and adds one (a title, an optional note,
due day and, in a household, assignee); Today lists open tasks due today or
earlier from every space. Both work without a connection: tasks and the
changes waiting to be sent are kept on the device, a notice says when the app is
offline and how many changes wait, and they are sent in order when it is back.
The server assigns every task's id; a retry after a lost reply creates nothing
twice. Changes made on another device arrive live. See decisions 89 to 95.

## Contacts

Home also keeps contacts: a name (required), role, phone, email and note, which
can be added, edited and deleted, and searched across all fields. A contact with
a phone number has a Call action and one with an email address a Write action,
which open the system's phone or mail app; an empty field has no action. An email
address that cannot be one is refused with a message. Contacts belong to the
current space (personal or household), follow the space switcher and work
offline like tasks. See decisions 96 to 99.

## Home inventory

Home also keeps an inventory of what you own and where it is: an item has a name
(required, up to 200 characters), a place, a quantity (a whole number from 1,
shown as 1 until you change it) and a note. Items can be added, edited and
deleted. Search takes several words and shows only the items whose name, place
and note together contain every one of them, ignoring case. Items belong to the
current space (personal or household), follow the space switcher and work
offline like contacts. An empty place or note stays empty. Built on web,
desktop, Android and iOS. On Android and iOS it is the only page of Home so
far: Home lists it, and the other sections appear once they have a screen there.
The Android and iOS code is unverified until built (iOS needs a Mac). The server database tests for
it (`apps/server/tests/behaviour.rs`) need `TEST_DATABASE_URL`. See decision
115.

## Notes

Home also lists the current space's plain-text notes, newest first. A note has
an optional title and optional text, at least one of them; the first line of
the text stands in for a missing title. People search in titles and text, edit
and delete. Notes follow the space switcher, work without a connection like the
tasks (they share the offline notice) and arrive live on other devices. A
deleted note stays on the server as a row without text so that other devices
hear of it. The web has a multi-line text field; the desktop field has one line.
See decisions 96 to 100.

### Recurring tasks

Home also holds recurring chores, maintenance, plants and pets: a name, a kind
and an interval of 1 to 365 days, filtered by kind, with "To do" and "Later"
lists. Checking one stores the day, not the time; it is due again from midnight
on that day plus the interval, and one never checked is due at once. A check
can be taken back, and a task edited or deleted. Today lists the due ones from
every space, overdue first with the number of days late. The lists move at
midnight and when the app returns to the front, and everything works offline.
Web and desktop only so far: the Android and iOS apps have the bindings but no
task screens. See decisions 96 to 98.

## Shared calendar

Entries have a title, a colour (one of the four area colours, always named in
words too) and a day. An entry is personal or belongs to a household, chosen
when it is made and not changeable later; every member sees and changes a
household's entries, and each entry names who made it. Home shows a month
starting on Monday with up to three markers a day, arrows, "Go to today" and,
for the tapped day, its entries with edit and delete; Today lists today's and
tomorrow's entries. Like tasks, entries are kept on the device, changed
offline and synced in order, and a deletion reaches other devices as a
tombstone. A day is the text `YYYY-MM-DD`, never converted, so an entry stays
on the same date in every time zone. See decisions 96 to 99.

**Not done:** the Android and iOS apps have no calendar screens yet (their
bindings in `ffi-mobile` are in place, as for tasks); times of day, repeating
entries, reminders and calendar sync are out of scope.

## Status

Shared calendar (2026-12-01, Linux x86-64 in a container): `cargo xtask ci`
passed up to its test step, where the desktop test binary could not link
(`libxkbcommon` is missing here); `cargo test --workspace --exclude desktop`
passed, as did the store and end-to-end tests against Postgres 16, the wasm
clippy check and `cargo xtask web`. The web app was used in a browser against
the in-memory server: adding entries, the month grid, markers, the day list
and Today. The desktop calendar compiled and passed clippy but was not run.
`cargo xtask bindings` and `cargo xtask android` did not run, and iOS was not
built.

Checked in this repository on Windows 11 (x86-64, MSVC), Rust 1.100.1, on
2026-11-30.

Households (2026-12-01, Windows; the switcher was reworked afterwards as the
avatar menu, on web with a look in the browser, and ported to desktop and
Android, which were built only, and to iOS, which was not built): `cargo xtask ci`, the wasm clippy check,
`cargo xtask web`, `cargo xtask bindings` and `cargo xtask android` passed, and
the store and end-to-end tests also ran against Postgres 16. The web app was
used in German against the in-memory server, at desktop and phone widths, light
and dark: opening a link, signing in, accepting, creating a link and leaving.
Declining, removing a member, pasting a link and keyboard-only use were not
tried by hand. The desktop app started but its household screens were not
looked at, the Android app was built but not run, and the iOS app was changed
but not built here; CI builds it. No `household://` link was opened on a
device.

The desktop and Android apps were looked at before the chat screens were
removed from them, and only built and tested since.

Translations (2026-11-30, Linux x86-64 in a container): `cargo xtask ci` passed,
and the web app (Chromium) and the desktop app (X11 with a software renderer)
were used in German, Spanish, French and Italian, following the device's
language and switching in Settings. The Android and iOS shells were changed but
not built here; CI builds both.

Admin page (2026-12-01, Windows): `cargo xtask ci`, the wasm clippy check,
`cargo xtask web`, `cargo xtask bindings` and `cargo xtask android` passed. The
web app was used against the in-memory server in German, light and dark, at
desktop and phone widths, partly by keyboard. The desktop and Android apps were
not run, iOS was not built, and Postgres was not tried.

Invite links (2026-12-01, Windows): `cargo xtask ci`, the wasm clippy check,
`cargo xtask web` and `cargo xtask bindings` passed, and the store and
end-to-end tests also ran against Postgres 16. The web app was used in German
against a Postgres server, dark at desktop width and light at phone width,
driven by script: creating, copying (the failure message only), cancelling,
registering through a link and opening a used one. Keyboard-only use was not
tried. Android was not rebuilt, iOS was not built, and the desktop app was not
run.

Profiles and the wizard (2026-12-01, Windows): `cargo xtask ci`, the wasm
clippy check, `cargo xtask web`, `cargo xtask bindings` and
`cargo xtask android` passed, and the store and end-to-end tests also ran
against Postgres 16. The wizard and profile page were used against the
in-memory server in the web app (German and French, light and dark, phone and
desktop widths, driven by script), the desktop app (light, wide, mouse and
keyboard) and the Android app (dark, emulator, phone width, English and
German). Keyboard-only use, the tablet and sidebar layouts of the new screens,
reduced motion and screen readers were not tried. The iOS app was changed but
not built here; CI builds it.

**Dialogs and the page island (#68).** On web and desktop, adding and editing
happen in a dialog opened from the add button, and the routine card has a round
check that animates, icon buttons and a delete confirmation. The area island
and a context island (search, add) replace the tag filter. `cargo xtask ci`,
the wasm clippy check and `cargo xtask web` passed. The web app was looked at in
Chromium and the desktop app under X11, both in English only; reduced motion
and the other languages were not looked at. The desktop dialogs do not trap
keyboard focus. The Android and iOS apps only got the floating area island
(they have no page screens yet); neither was built after this change.

| Part | State | What was checked here |
| --- | --- | --- |
| Rust workspace, including desktop on Windows | **Built, tested and run** | `cargo xtask ci`: dependency rules, translations, format, clippy, tests. The desktop app was used by mouse and keyboard, at wide and phone widths. |
| Shared crates for wasm32 | **Built** | Clippy passes. |
| Web app | **Built and run** | Used in a browser at phone, tablet and desktop widths. |
| Android app | **Built and run** | `cargo xtask android`; used on an emulator at phone width, and the sidebar layout seen. |
| iOS app | **Never built** | Needs macOS and Xcode. |
| Desktop on Linux | **Built and run** | In five languages, by mouse; not by keyboard. |
| Desktop on macOS | **Never built** | |
| Screen readers | **Not tried** | Known desktop gaps are in the design system document. |
| Server (Laravel for Rust, Postgres) | **Tested** | The behaviour suite and the end-to-end tests ran against Postgres 16 on Linux, as did `server migrate --force` and the migrated schema compared with the SQL it replaced. No deployment. |
| Dockerfiles, `compose.yaml` | **Written** | Compose file validates. No image was built, nothing was deployed. |

## Layout

```text
crates/protocol         wire types shared by server and clients
crates/platform         Http, Storage, Clock, Keychain, Spawner traits
crates/platform-native  their tokio implementations
crates/i18n             every visible text in each language, and locale formats
crates/core             client state machine (package app-core)
crates/design-gen       build tool: design tokens to code for each app
crates/ffi-mobile       UniFFI wrapper for Swift and Kotlin
crates/ffi-web          wasm-bindgen wrapper for the browser
apps/server             Laravel for Rust application, laid out as `laravel new` makes it:
                        `src/{routes,http,config,services,repositories}`,
                        `database/migrations` (Postgres schema), and the server's own
                        frontend (Inertia, React, Tailwind) in `resources/`
apps/desktop            GPUI app (all GPUI code lives here)
apps/web  apps/ios  apps/android
apps/mobile             React Native (Expo, TypeScript) app that replaces the four shells
                        above (#76); every feature of them
design/                 design tokens and fonts, the source of every app's look
xtask/                  build orchestration
```

## Prerequisites

- Rust via [rustup](https://rustup.rs). `rust-toolchain.toml` selects the
  version; run `rustup toolchain install` once if it is not fetched
  automatically.
- Git. The first desktop build clones the Zed repository, which is large.
- Windows: Visual Studio C++ build tools and a Windows SDK.
- Linux, for the desktop app (list from the CI workflow, untested):

  ```bash
  sudo apt-get install build-essential clang cmake libasound2-dev \
    libfontconfig-dev libglib2.0-dev libssl-dev libva-dev libvulkan1 \
    libwayland-dev libx11-xcb-dev libxkbcommon-x11-dev libzstd-dev
  ```

- Web: Node.js 24 or newer.
- macOS desktop and iOS: a Mac with Xcode.

## Quick start

Start Postgres (see [Server](#server)), then the server, which needs
`DATABASE_URL`:

```powershell
$env:DATABASE_URL = "postgres://household:household@localhost:5432/household"; cargo run -p server -- migrate --force; cargo run -p server
```

Start a desktop client in a second terminal:

```powershell
cargo run -p desktop -- --profile ada
```

Start the web app in a third:

```powershell
cargo xtask wasm
```

```powershell
npm --prefix apps/web install
```

```powershell
npm --prefix apps/web run dev
```

Open <http://localhost:5173> and create an account. The first one is the admin.

## Profile

After the first sign-in, Knolle the mascot welcomes a person and a short wizard
asks for a **handle** (3 to 30 of a to z, digits and `_`, unique) and a first
name. Language and region, a picture (JPEG, PNG or WebP up to 5 MB) and a
birthday may be skipped. An account without a handle or first name, older ones
included, sees the wizard at its next sign-in.

**Profile**, the first entry of the **Settings** menu, changes every detail
later, and holds the password change and **Sign out**. Other people see only the handle; nobody but its owner can
read the rest. Language, date and number format, currency and first day of the
week follow each device until chosen, and a choice applies on all of the
person's devices.

## Households

Anyone with an account can create a household and belong to several. The
**space switcher**, the avatars of the current space's members at the top right of
every screen, opens a list of the personal space and the households, each with
its members' avatars, and remembers the choice on the device. Its last entry
leads to the household screen, as does **Household** in the Settings menu: members,
invites, leaving, and creating or joining another household. All of it needs a
connection to the server. Avatars are initials on a colour: a person's picture
is shown only to them.

Whoever creates a household is its **owner**. The owner invites and removes
members; members see each other's handles and can leave. A removed member loses
access at once; their app notices within 20 seconds or at the next visit to the
screen. The owner can leave once the others are removed, and a household is
deleted when its last member leaves.

A household invite link looks like `https://household.example/join#<token>`. It
lets one existing account join, expires after 1, 7 (the default) or 30 days, is
shown once, and can be cancelled while open. It never creates an account: a
person without one registers if registration is open, or else asks the admin
for a server invite, and then comes back to the link. Opening it shows who
invites them to what, with accept and decline, and survives signing in and an
app restart. Declining leaves the link as it was.

The web app opens such links. The Android and iOS apps open the form
`household://join#<token>`, which the web page offers on phones; a server's own
web address cannot be claimed by an app built without knowing it. Every app also
takes a pasted link on the Household screen; the desktop app has only that.
A link made in a native app starts with that app's server address, which opens a
page only where the web app is served there, as with `compose.yaml`.

## Admin page

The admin of a server, and nobody else, sees **Server** in the Settings menu of
the web app, or opens `/admin`, which shows the same page. For everyone else that address shows the same "Page not found" as any
address that does not exist. The desktop, Android and iOS apps have no admin
page. It needs a connection to the server.

| Section | What it sets |
| --- | --- |
| Registration | Who may create an account: **Open** (anyone who can reach the server) or **Invite only** (the default). Changes apply to the next registration, without a restart. |
| Invites | Creates a link that makes one account and expires after 1, 7 (the default) or 30 days. The link is shown once, to copy and send by any channel; no email is sent. Open invites are listed with when they were created and when they expire, and can be cancelled. |

### Invite links

A link looks like `https://household.example/invite#<token>` and opens the
registration form. A used, expired or cancelled link says why and creates
nothing. With registration **Open** nobody needs a link, but open links keep
working. Whoever is signed in is asked to sign out first. The server keeps only
a hash of the token, and the token is not in the part of the address that
browsers send to servers. Links are opened in the web app only; accounts made
this way sign in on every app.

A new section is a card in `apps/web/index.html` with its own file in
`apps/web/src/admin`.

## Server

```powershell
cargo run -p server
```

The first command applies the migrations, which are part of the binary, and
must run again after each update (the container image does it at start). With
several instances, run it from one.

| Variable | Default | Meaning |
| --- | --- | --- |
| `SERVER_HOST`, `SERVER_PORT` | `127.0.0.1`, `8080` | Listen address |
| `DATABASE_URL` | `postgres://household:household@127.0.0.1:5432/household` | Postgres connection string. Only Postgres is supported |
| `APP_KEY` | none | Encrypts the cookies of the server's own pages. Needed for `/` and for the 404 answer of unknown paths; the API itself works without. `server key:generate --show` makes one |
| `APP_URL` | `http://localhost:8080` | Public address. The server answers only for this host and its subdomains and sends a 400 for any other `Host` |
| `TRUSTED_PROXIES` | none | Addresses or networks of the reverse proxies in front of the server, separated by commas, so that rate limits see client addresses |
| `REQUESTS_PER_MINUTE` | `1200` | API requests per client address |
| `SIGN_INS_PER_MINUTE` | `30` | Signing in, registering and checking invites, per client address |
| `CORS_ORIGINS` | `http://localhost:5173` | Comma separated browser origins |
| `BCRYPT_ROUNDS` | `12` | Cost of password hashes |
| `APP_DEBUG` | `false` | Keep it off in production: debug mode shows errors to anyone |

Settings can also go in `apps/server/.env` (copy `.env.example`; it is not
committed). Real environment variables win. Other settings of the framework are in its
[configuration guide](https://laravel.com/rust/docs/configuration).

The server also has pages of its own, built with Inertia, React and Tailwind in
`apps/server/resources`. Today there is one, `/`, which only says the server is
running; the admin settings will move there. Build them once for the server to
serve (the container image does it):

```powershell
npm --prefix apps/server install
npm --prefix apps/server run build
```

While working on them, `npm --prefix apps/server run dev` runs the server and
Vite together, with reloads (this needs `APP_KEY`). `run check` formats and
lints, and `run types:check` checks the types.

Endpoints: `GET /health`, `POST /api/register`, `POST /api/login`,
`GET /api/session?version=` (the account behind the token; `426` if the
protocol version is not supported), `POST /api/logout`, `POST /api/password`,
`POST /api/invite` (whether an invite
works), `GET`/`PUT /api/admin/settings` (registration `open` or `invite`),
`GET`/`POST /api/admin/invites`, `DELETE /api/admin/invites/{id}` (the
`/api/admin` routes are admin only; anyone else gets 404), `GET /api/channels`,
`GET`/`POST /api/channels/{id}/messages`. For
households: `GET`/`POST /api/households`, `GET /api/households/{id}`,
`DELETE /api/households/{id}/members/{user}`,
`POST /api/households/{id}/invites`,
`DELETE /api/households/{id}/invites/{invite}`, `POST /api/household-invite`
(what a link offers, open to anyone who has it) and
`POST /api/household-invite/accept`. Ctrl-C or SIGTERM lets requests in
progress finish before exit.

With Postgres, through Docker (**untested here**):

```powershell
docker run -d --name household-postgres -p 127.0.0.1:5432:5432 -e POSTGRES_USER=household -e POSTGRES_PASSWORD=household -e POSTGRES_DB=household postgres:17-alpine
```

```powershell
$env:DATABASE_URL = "postgres://household:household@localhost:5432/household"; cargo run -p server
```

Container image (**untested here**):

```powershell
docker build -f apps/server/Dockerfile -t household-server .
```

## Coolify (never deployed)

`compose.yaml` is the deployment: Postgres, the server, and nginx serving the
web app and forwarding `/api` and `/health`. It speaks plain HTTP, so it
publishes only `127.0.0.1:8765` on the host; add HTTPS before giving it a domain
and add the proxy to `TRUSTED_PROXIES`.

1. Add a resource from the Git repository with the **Docker Compose** build
   pack, base directory `/` and compose file `/compose.yaml`.
2. Leave every domain field empty, including generated ones.
3. Add an environment variable `APP_KEY`. Make the value with
   `cargo run -p server -- key:generate --show` (or `server key:generate --show`
   in any built image) and keep it: changing it signs the server's own pages
   out. `compose.yaml` refuses to start without it.
4. Add an environment variable `APP_URL`, the public address, such as
   `https://example.com`. The server answers only for this host and its
   subdomains and sends every other request a 400, so `app.example.com` and
   `api.example.com` work with `https://example.com`. For the SSH tunnel below,
   use `http://localhost`.
5. Check that `SERVICE_PASSWORD_POSTGRES` is listed under the environment
   variables, then deploy.

Reach it through an SSH tunnel from your own machine, with your SSH user and
host:

```powershell
ssh -N -L 8080:127.0.0.1:8765 user@your-server
```

Then open <http://localhost:8080>. The desktop app works through the same tunnel
with `--server http://127.0.0.1:8080`.

Both images compile Rust and fetch the desktop app's large Git dependencies, so
the build needs ample memory and disk. Data is kept in the `household-db`
volume; backups are not set up. All users share the per-address request limit.

## Mobile app (React Native, #76)

`apps/mobile` is the frontend that is replacing the desktop, web, Android and
iOS shells. It is TypeScript on Expo and talks to the server over REST; no Rust
runs on the client. Texts are JSON files for i18next in
`apps/mobile/src/i18n/locales`, in all five languages.

```powershell
npm --prefix apps/mobile install
npm --prefix apps/mobile run check
npm --prefix apps/mobile run android
```

`check` runs the type check, the translation check and the tests; `android` needs the
server on port 8080. Set `EXPO_PUBLIC_API_URL` to reach a server elsewhere (the
Android emulator uses `http://10.0.2.2:8080` by default).

Done: sign-in and registration (also through an invite link), the questions after
the first sign-in, the space switcher, tasks and routines, calendar, notes,
contacts and the home inventory (all of which work offline: changes wait in a
queue on the device and are sent when the server is reachable), profile with
picture, language and region, password, appearance, households with invite links,
the server's admin page, and the mascot. Links of the form `household://join#token`
and `household://invite#token` open the matching screen.

Verified: type check, translation check, and unit tests of the offline logic, the
sync, the invite links and the mascot. The screens were also tried in a browser
(through react-native-web, not a dependency) against a stand-in for the server that
only answers the paths they use: sign-in, onboarding, tasks, routines, calendar,
notes, contacts, the settings menu and profile. Not verified: a device or emulator,
the real server, picture upload, the household and admin pages with real data, and
deep links.

## Desktop

```powershell
cargo build -p desktop
```

```powershell
cargo run -p desktop -- --server http://127.0.0.1:8080
```

| Flag | Meaning |
| --- | --- |
| `--server URL` | Server address (or `HOUSEHOLD_SERVER`) |
| `--profile NAME` | Separate settings and saved session, to run several users |
| `--ephemeral` | Save nothing, and leave the OS keychain alone |

## Web

`cargo xtask wasm` builds the core for the browser into `apps/web/src/pkg` and
generates the design files. Run it again after changing Rust code or
`design/tokens.json`. The first run installs the matching
`wasm-bindgen` CLI under `target/tools`.

Production bundle, in `apps/web/dist`:

```powershell
cargo xtask web
```

The development server proxies `/api` and `/health` to port 8080. A bundle expects
the API on its own origin; otherwise set `VITE_SERVER_URL` when building and
`CORS_ORIGINS` on the server.

## Android

On Android 17 and newer, a debug build asks for access to nearby devices at
start. Allow it, or the app cannot reach the development server.

Needs: Android SDK (platform 37.1) and NDK, JDK 17 or newer, and:

```powershell
cargo install cargo-ndk
```

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
```

Set `ANDROID_HOME` (and `ANDROID_NDK_HOME` if the NDK is elsewhere), then:

```powershell
cargo xtask android
```

This builds the `.so` files into `jniLibs`, generates the Kotlin bindings and
design files and runs Gradle through the wrapper, which downloads Gradle 9.9.3 on first use. To
use Android Studio, run it once first, then open `apps/android`. The emulator
reaches the server at `http://10.0.2.2:8080`; override with the `householdServer`
Gradle property. A physical device also needs the server to listen on a
reachable address (see the warning at the top).

## iOS (never built)

On a Mac with Xcode and [XcodeGen](https://github.com/yonaskolb/XcodeGen)
(`brew install xcodegen`):

```bash
cargo xtask ios
```

This builds the device and simulator libraries, generates the Swift bindings,
packages an XCFramework, generates `apps/ios/Household.xcodeproj` and makes an
unsigned simulator build. Open the project in Xcode to run it. Installing on a
device needs a signing team (paid Apple Developer Program). The server address
is `HouseholdServer` in `apps/ios/project.yml`.

## Design

Colours, type, spacing, shapes and icons come from `design/tokens.json`; see the
[design system](docs/design/DESIGN-SYSTEM.md). The build of each app picks up a
change. To generate the web, Android and iOS files without building:

```powershell
cargo xtask design
```

## Languages

Every app starts in the device's or browser's language if it is one of English,
German, Spanish, French and Italian, and in English otherwise. The profile page
(and the wizard) chooses another one, saved to the account. The texts are in
`crates/i18n/locales`; [docs/TRANSLATIONS.md](docs/TRANSLATIONS.md) explains
how to change them and add a language. Check them with:

```powershell
cargo xtask i18n
```

## Mobile bindings on any OS

```powershell
cargo xtask bindings
```

Writes Swift and Kotlin sources to `target/bindings`, which is the quickest way
to see the API the mobile shells use.

## Tests and checks

```powershell
cargo xtask ci
```

That is the dependency rules, the translation check (`cargo xtask i18n`),
`cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test --workspace`. For wasm:

```powershell
cargo build -p app-core -p ffi-web --target wasm32-unknown-unknown
```

- `crates/core/tests`: the core against fake platforms, with a manual clock. No
  network, threads or UI.
- `apps/server/tests/behaviour.rs`: what the services and repositories do, on
  Postgres, through the application. Each test runs in a transaction that is
  never committed, so the locking that keeps concurrent registrations and
  invites exact is not exercised there: the tests check the outcome only.
- `apps/server/tests/e2e.rs`: the real application on a loopback port and real
  cores talking to it: sign-in and the session check, version mismatch, polling
  for what others changed, profiles, households, invites, tasks, contacts and
  notes over HTTP.
- `crates/i18n`: the catalogs agree, English fills in for missing texts, and
  numbers, amounts, durations, dates and plurals differ per language.

The server tests need Postgres, and a role that may create databases, because
every test gets a copy of the database:

```powershell
$env:TEST_DATABASE_URL = "postgres://household:household@localhost:5432/household"; cargo test -p server
```

## Known limitations

- No password reset by email, account deletion, channel
  management or uploads other than the profile picture. Sessions last 30 days.
- Sign-in, registration and password change were exercised through the core and
  the server tests. Of the four apps, only the web app was run against an account
  here (registration, sign-in and sign-out); the iOS shell was never built.
- Only the web app has addresses, and only `/`, `/admin`, `/invite` and `/join`
  name a page. The other apps cannot open a server invite link.
- A household has one owner, who cannot hand it on, and cannot be renamed.
- Another app on a phone could also claim `household://` links.
- No app shows the connection status any more; errors are still reported.
- Profile pictures are stored as uploaded, metadata included, and cut to a
  circle from their middle. The desktop app may show a photo unrotated.
- The desktop app takes a birthday as typed text (year-month-day); Android's
  date picker is in the system's language, not the app's.
- Unsent messages and history are lost when an app restarts.
- One server instance only.
- Clients trust only the bundled web root certificates.
- Screen reader support in the desktop app has gaps (see the design system).
- Five languages, none right to left. The desktop app notices a change of the
  system's language only after a restart.
- Server messages are not shown; the core describes errors by their code.
