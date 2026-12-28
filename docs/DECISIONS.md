# Decisions

Choices made while implementing [ARCHITECTURE.md](ARCHITECTURE.md), dated
2026-11-30. Entries marked **Deviation** differ from the spec.

## The spec's open questions

| Question | Decision | Why |
| --- | --- | --- |
| Hand-rolled effects or Crux? | Hand-rolled | One actor task that handles messages in order is under 800 lines, uses no framework concepts, and is fully testable with fakes. Revisit if effects multiply. |
| Web: TypeScript or GPUI wasm forks? | TypeScript over wasm | The spec's recommendation. Native text input and accessibility come free. |
| Wire format | JSON | Easy to debug. The types are shared, so changing it stays local. |
| First mobile platform | Neither was run | Both are written. Android is the better one to bring up first because it builds on any OS. |
| GPUI source | Upstream Zed, tag `v1.30.2` (`610ea4b`) | A release tag is a better pin than a commit from `main`. |

## Workspace

1. **Deviation:** the core's package is `app-core` (in `crates/core`). A
   package named `core` collides with Rust's built-in `core` crate.
2. **Deviation:** a new crate, `crates/platform-native`, holds the tokio,
   reqwest, tokio-tungstenite and file implementations. The spec puts native
   implementations in `apps/desktop`, but mobile and the integration tests
   need the same ones. Only the OS keychain stays per shell.
3. `ARCHITECTURE.md` moved from the repository root to `docs/`.
4. `server-core` exists (the spec marks it optional).
5. Toolchain pinned to Rust 1.100.1. The root `Cargo.toml` repeats two of
   Zed's `[patch.crates-io]` entries (`async-task`, `calloop`), because GPUI is
   developed against them.
6. `cargo xtask rules` checks the dependency rules: no GPUI, UniFFI or runtime
   crate reachable from `protocol`, `platform` or `app-core`, and `protocol`
   depends only on `serde` and `uuid`.

## Core

7. **Deviation:** a `Spawner` trait joins `Http`, `Storage`, `Socket`, `Clock`
   and `Keychain`. "The core owns its async work" and "no runtime types in the
   core" together require the executor to be injected.
8. `Send` and `Sync` bounds apply on native targets only (`MaybeSend`,
   `MaybeSync`), because browser objects cannot cross threads.
9. `Socket` is a pair of channels, not a trait object with read and write
   methods. Both implementations become one small pump.
10. All state belongs to one actor task. Observers are called from it, so
    calls are serialised and ordered.
11. Large lists use **windows**, not diffs. The view model carries at most 500
    messages of the selected channel (50 by default). `LoadOlder` and
    `SetWindow` move the window.
12. `draft_revision` tells shells when to overwrite their text field, so the
    echo of the user's own typing never moves the cursor.
13. The event and view model sets are larger than the sketch: login and logout,
    retry and discard, paging, foreground and background.
14. Message cache and unsent messages live **in memory only**. Restarting an
    app resyncs, and loses messages that were never confirmed. Offline-first
    sync is a non-goal. **Replaced for tasks by 89 to 94**, which keep data on
    the device and sync it; the chat stand-in still follows this one until it
    is removed.
15. Reconnect uses exponential backoff with jitter (0.5 s doubling to 30 s).
    A ping every 20 s, with a 45 s silence limit, detects dead sockets and
    hung connection attempts.

## Protocol and server

16. One global sequence, starting at 1 with no gaps. Every user sees every
    channel. There are two seeded channels and no channel management.
17. `Ready` carries `resumed`. If the client is more than 1000 events behind,
    or ahead of the server, it is `false` and the client refetches over REST.
18. Nonces are unique per author. `Ack` carries the sequence number, `Error`
    may carry the nonce it answers, and `Pong` was added.
19. Sends are published under one lock, so subscribers see events in order. A
    commit whose result was lost is broadcast before the next event.
20. A connection that falls behind the broadcast buffer is closed, so that it
    resumes instead of silently skipping events.
21. **Accounts.** Superseded by 53: sign-in was a name-only stand-in.
22. Rate limits: 100 REST requests at once, then 20 per second, per client
    address; 30 messages at once, then 5 per second, per user. A client with
    more than 30 queued messages sees the excess marked failed, with a retry
    button. Behind a reverse proxy the address limit would be shared.
23. Auth and rate limiting are small `axum` middleware functions on the tower
    stack, not third-party layers.
24. Superseded by 53: the server no longer falls back to memory by itself.
25. **Deviation:** no upload endpoint. The chat stand-in has nothing to upload.
26. One server instance. Redis or NATS is needed before running more.

## Platforms

27. reqwest 0.12 with `ring` and bundled web PKI roots. Newer defaults pull in
    a TLS backend that needs more build tools, and a platform certificate
    verifier that needs JNI setup on Android. The cost: user-installed and
    corporate root certificates are not trusted.
28. Desktop keychain: the `keyring` crate. `--ephemeral` and `--profile` flags
    make it easy to run several users.
29. The desktop text field is adapted from GPUI's `input.rs` example, because
    GPUI has no text input widget.
30. Web: settings in `localStorage`, the session token in `sessionStorage`.
    Each tab signs in separately, and any script on the page could read the
    token.
31. Mobile types are mirrored in `ffi-mobile` with exhaustive conversions, and
    renamed (`HouseholdSnapshot`, `HouseholdEvent`) to avoid Android and Swift clashes.
32. **Deviation:** iOS ships an XcodeGen `project.yml` instead of a committed
    `.xcodeproj`, which cannot be reliably written by hand without Xcode.
33. The Gradle wrapper pins Gradle 9.9.3 and verifies the distribution's
    SHA-256. Local builds and CI both use it.
34. `xtask` installs the matching `wasm-bindgen` CLI under `target/tools`.
35. Only Android debug builds declare and request `ACCESS_LOCAL_NETWORK`, which
    Android 17 requires to reach a server on the local network. A release build
    is expected to use a public server; pointing one at a local address needs
    the permission too.

## Household

36. **Postgres is the only database**, for self-hosted installs too. One set of
    migrations and one database to test. Memory is opt-in (53).
37. Names come from the organization: `com.schnurrpfeiferei.household`. The
    core's chat types keep their names until the stand-in feature is replaced.
38. `compose.yaml` is the Coolify deployment; there is no separate local compose
    file. nginx serves the web app and forwards the API, so both share an origin.
    Only a loopback port is published, reached over SSH, until sign-in is real
    (21).

## Design system

39. `design/tokens.json` is the only source of design values. The build-only
    crate `design-gen` turns it into CSS, Rust, Kotlin and Swift; nothing it
    writes is committed. The desktop app generates in its build script, the
    others through `xtask`.
40. **Licence exception to rule 26:** Newsreader and Figtree use the SIL Open
    Font License 1.1, approved by the operator on 2026-11-30 because it allows
    free commercial use. The files are unmodified, shipped with their licence
    texts. Provenance is in the design system document.
41. Static font files, not variable ones: every UI toolkit picks them by name or
    weight in the same way.
42. The shown screen and the appearance are core state. The appearance is saved
    on the device; the screen is not, and signing out returns to Today.
43. ~~A "Design components" screen under Settings shows every component with
    example data.~~ Removed by 112.
44. The desktop build includes the generated design module with
    `allow(dead_code)`: it mirrors the whole token file, used or not.
45. **No app shows the template's chat** (operator, 2026-11-30). The protocol,
    server and core keep it until the first real synced feature replaces it and
    takes over its connection, resume and retry handling.

## Languages

46. **One catalog per language in Fluent syntax**, compiled into the new
    portable crate `i18n`, which the core re-exports. Shells look their labels
    up through it (`Texts`, also exported to Swift, Kotlin and the browser), so
    no shell keeps texts of its own and no platform string format (Android
    resources, Apple string catalogs) is used, except the generated
    `InfoPlist.strings` for the iOS permission prompt. Fluent handles plurals
    and word order; its crates are MIT or Apache-2.0.
47. **ICU4X** (Unicode-3.0 licence, allowed) writes numbers, amounts and dates
    with CLDR data. With Fluent, it grows the web app's wasm module from 0.55
    to 1.36 MB (156 to 410 kB compressed), mostly locale data for every
    language ICU knows; generating data for our five only would shrink it.
    Durations and the place of the currency symbol are catalog texts, so that
    translators control them. ISO 4217 fraction digits are a short table in
    `i18n`.
48. **The language is core state.** Shells report the device's preferred
    languages; the first supported one wins by primary subtag, else English. A
    choice in Settings overrides it and is saved on the device, like the
    appearance (42), not with the account.
49. **The core keeps errors as values** and words them when it builds the view
    model, so they change with the language. It no longer shows the server's
    English `ApiError.message` or the platform's error text: it describes the
    error code, or says the server was unreachable or answered with a status,
    and logs the detail.
50. The view model carries the connection status in words (`status`), so the
    four shells no longer each map the state to text.
51. Language pickers name each language in its own language, marked with that
    language for screen readers, so that people find theirs in any language.
52. `cargo xtask i18n` (in `cargo xtask ci`) finds missing keys, lost
    placeholders, unknown and unused keys, and prose in the shells' UI files.
    The last is a heuristic over source text; a line may opt out with an
    `i18n-exempt` comment that gives the reason.

## Accounts

53. **Email and password accounts.** Passwords are hashed with Argon2id
    (`argon2` crate, default parameters) on a blocking thread, 8 to 256
    characters. Emails are stored lower-case and unique. The display name is
    the part before the `@`, so other members see no more than that. Wrong
    password and unknown email give one answer, and an unknown email still
    costs one hash. Protocol version 2 is the minimum: a pre-accounts client
    sending `{"username"}` gets 426 and "update", and an old socket gets
    `VersionMismatch`.
54. **The first account is the admin**, decided inside the registration
    transaction under an advisory lock, and a partial unique index allows only
    one admin. The admin is never changed or transferred here.
55. **Registration mode is a row in `server_settings`** (`open` or `invite`,
    default `invite`), not an environment variable, so it changes without a
    restart. The settings routes check the admin flag on the server for every
    call. Anyone else, signed in or not, gets the same 404 as for a path that
    does not exist. The way in under `invite` is an invite link (74).
56. **Sessions** expire after 30 days (`session_ttl`) and are deleted when
    they are signed out. Changing the password ends the account's other
    sessions and keeps the one that changed it. A session that expires while a
    WebSocket is open ends at the next connect, not mid-connection.
57. **Rate limits.** Sign-in and registration: 20 at once, then one every 2 s
    per client address, and 10 at once, then one every 10 s per email, so a
    spread-out guess is slowed too. The address comes from `X-Forwarded-For`
    only when `PROXY_HOPS` says how many proxies are in front, counted from the
    right, because anything further left can be forged. `compose.yaml` sets 1
    for nginx.
58. **A real install needs a database.** Without `DATABASE_URL` the server
    refuses to start unless `ALLOW_MEMORY_STORE=1`.
59. **Migration 0002** keeps old name-only users and their messages, but with
    no email or password nobody can sign in to them, and their sessions are
    expired. Nothing is deleted.
60. The desktop `--user NAME` flag is gone: a password does not belong on a
    command line, where other users' `ps` shows it.
61. The platform `Http` trait gained `Put`, for the settings route.

## Admin page

62. **Web only**, by the ticket (#42). The core holds its state and rules, but
    the desktop and mobile shells never navigate to it, and `ffi-mobile` has no
    name for the screen: it maps it to Settings, which no app can reach that
    way.
63. The core learns who is the admin from the sign-in reply and, for a restored
    session, from `is_admin` in the WebSocket `Ready`. The field is additive, so
    the protocol version stays 2. It is not saved on the device. Until the server
    has said, the admin address shows the previous screen.
64. **Addresses and "not found".** The web app sends the path to the core
    (`OpenAddress`), which answers with the screen, its path and `not_found`.
    Only `/` and `/admin` exist. Anyone who may not see `/admin`, signed out
    included, gets the page that every unknown path gets. Before this, any path
    showed the app. The other screens have no address of their own yet.
65. `/api/admin/settings` checks who is asking before it reads the body, and
    answers other methods like a missing path, so that neither a malformed
    request nor a wrong method shows that the path exists.


## Profiles

66. **The handle is the public name.** `User.name` on the wire is the handle, or
    empty before one is chosen. Migration 0003 adds a generated `public_name`
    column: the handle, else, for name-only users from before accounts, the name
    they chose. The old email-based `name` is never read again, and new accounts
    store none. This replaces the display name of 53.
67. **A profile is reachable only through its owner's session**
    (`/api/profile`). There is no route that names another account, so asking for
    one gets the answer for a path that does not exist. Updates carry only the
    fields that change; an empty string removes one. All of it is additive, so
    the protocol version stays 2; older clients see empty author names until
    people choose handles.
68. **Language and region are account settings** that follow the device until
    chosen, replacing the device-saved language of 48. A copy of the language is
    kept on the device until sign-out. A format locale writes numbers and dates;
    numbers inside a text's placeholders follow the language. The first day of
    the week comes from ICU4X, the currency of a region from a table in `i18n`
    (US dollars for a region it lacks). The desktop app takes the format locale
    from the system's first preferred language.
69. **The wizard is core state.** It starts when a session's profile first
    arrives without a handle or first name. A device that saw the profile
    complete remembers it until sign-out, so a later start does not wait for the
    server. Required steps save before moving on.
70. **Pictures** are JPEG, PNG or WebP up to 5 MB, decoded by the server
    (`image` crate, at most 8000 pixels a side) to prove they are pictures,
    stored in Postgres as uploaded and sent as base64 in JSON, like every other
    body. Shells crop them for display. The Android and iOS apps upload other
    kinds, such as HEIF, as a smaller JPEG copy. Metadata is kept, since only
    the owner can read the file; stripping it is due before anyone else can.
71. **A birthday in the future** is judged against the device's date by the
    core. The server accepts any date that has begun somewhere (UTC+14), as it
    does not know the sender's time zone. Dates use `jiff`.
72. **The first drawing, a figure animated from the core, was replaced** by the avatar
    (decision 164). It played short moves once and held still; GPUI did not read the
    system's reduced-motion setting, and calling the system would need `unsafe`, so the
    desktop app asked `powershell`, `defaults` or `gsettings` once at start.
73. **No name or connection status in the sidebar**, at the operator's request
    when approving the mock. Phones never showed them.

## Invite links

74. **The token is the address's fragment** (`/invite#<token>`). Browsers do
    not send it, so no proxy or server log holds it; the app sends it only in
    request bodies. The database keeps its SHA-256 hash, as for sessions, so a
    link is shown once and cannot be shown again.
75. **A link given at registration must work, even while registration is
    open**, and is used up. It is marked in the transaction that creates the
    account, with the row locked, so it makes one account however many try, and
    a registration that fails, such as for a taken email, leaves it unused.
    Used, cancelled and expired rows are kept, so that their links can say why.
76. **`/api/invite` tells anyone who holds a token why it does not work**, under
    the sign-in rate limit. Tokens carry 244 random bits, so they cannot be
    guessed. The field in `RegisterRequest` and the error codes are additive:
    the protocol version stays 2.
77. **Invites last whole days**: 1, 7 or 30 in the web app, 1 to 365 on the
    server, 7 if unsaid. The admin's list shows the time too, which tells apart
    invites made on one day.

## Households

78. **Household invites are their own links, paths and table**, apart from the
    server's: one admits an existing account to one household, the other creates
    an account. Neither token works as the other. The routes and error codes
    are additive, so the protocol version stays 2.
79. **The server decides every permission in the transaction that makes the
    change**, with the household's row locked. A household that a person is not a
    member of answers like one that does not exist (404). A member asking for
    something only an owner may do gets 403, as they know the household exists.
80. **The only owner cannot leave while others are members**, as nothing makes a
    second owner yet. Handing it on silently would give rights nobody asked
    for; this can be relaxed without changing data. The last member to leave
    deletes the household and its invites, after a warning.
81. **A link is used up only by joining.** A member who opens one keeps their
    membership and leaves it open; accepting again succeeds for whoever it
    admitted, so a lost reply can be retried. Declining only forgets the link on
    that device.
82. **The opened invite is kept in the keychain** until it is answered, so that
    it survives registering, the wizard and a restart. Signing out on purpose
    forgets it. The web app's keychain lasts as long as the tab.
83. **Clients poll** the household list with the connection's 20 second ping
    instead of getting a message about changes. Access ends on the server at
    once either way.
84. **Apps open `household://join#token`.** Universal and app links need a
    domain that is known when the app is built, which a self-hosted server does
    not have. Another app could claim the scheme, so pasting stays possible and
    opening a link never joins by itself. The desktop app has no installer to
    register a scheme.
85. **The space is a setting of the device**, not the account, and falls back to
    the personal space when its household is gone from the list. No data differs
    by space yet.
86. **The household invite screen** had a greeting figure in every state; the avatar
    replaced it (decision 164) and that screen shows none.
87. **The space switcher is the member avatars of the current space**, at the
    right of the header beside the profile and settings buttons; it opens a
    menu, and the name of the space is only for assistive technology and a
    hover. Every screen keeps its visible title. Avatars
    are initials, as pictures are served to their owner only (70), so
    `Household` carries its members on the list too, additive like the rest.
88. **Managing households lives in Settings**, with a link from the menu, rather
    than as a page of its own in the sidebar.

## To-do tasks and offline use

89. **The server assigns every task id.** The ticket let devices choose ids; the
    operator asked for ids from the server (2026-12-01). A device that creates a
    task offline has no id, so each create carries a `key`, a random value that
    only makes a retry safe: the server remembers it per account and answers a
    repeated key with the task it made, creating nothing. Keys are never an
    identity and are scoped to the account, so nobody can collide with or learn
    another person's key. Nothing needs the "refuse an id owned by someone else"
    rule: a key of someone else's is simply a new task, and a task id of one's
    own that one cannot see answers 404 like a task that does not exist.
90. **Shared rules live in `protocol` as constants** (`MAX_TASK_TITLE_CHARS`,
    `MAX_TASK_NOTE_CHARS`, the path functions, the wire types), because
    `protocol` may depend only on `serde` and `uuid`. The checks that use them
    (trimming, a title of 1 to 200 characters, a note of up to 2000, a due day
    that is a real `YYYY-MM-DD` date, an assignee who is a household member) are
    written twice: in `server-core`, which decides, and in the core, which only
    spares a person from queuing what the server is sure to refuse. A mismatch
    can therefore only make the core too strict or too lax, never grant
    anything.
91. **Last change to reach the server wins.** Every create or tick takes the next
    task *version* from a row that the transaction locks, so versions follow
    commit order and "everything after version N" cannot miss a change that
    committed late. A client holds a task only if its version is newer than the
    one it has. Ticking a task to the state it is already in changes nothing and
    announces nothing, so a retry is harmless too. The queue is sent in order, so
    a person's own changes reach the server in the order they were made.
92. **How a device syncs.** `GET /api/tasks?since=N` returns what changed after
    version N together with the head, which is read first so that a task
    committed meanwhile is not skipped. A device fetches after every handshake
    and after joining a household (from 0, as the new household's tasks are
    older than its position), and `ServerMsg::TaskChanged` delivers changes to
    everyone who can see the task while connected. Whoever is a member when a
    change is made hears of it; one who leaves has the household's tasks
    dropped when the household list next shows it. `ServerMsg::TaskChanged` and
    the new error codes are additive, so the protocol version stays 2.
93. **The device keeps its tasks and queue as JSON under one storage key**,
    `tasks`, with the signed-in account's id. A restart reads it before any
    network, so tasks show and can be changed while offline. It is kept when a
    session expires, so that unsent changes are not lost, dropped when someone
    signs out on purpose, and discarded when another account signs in. A queued
    change is sent one at a time; a network error, a 5xx, 408 or 429 is tried
    again at the next 20 second tick (the create key makes that safe), and any
    other refusal drops that change with a message. A tick on a task whose
    create was refused is dropped with it. Rows carry an opaque id, the key for
    a task not yet known to the server, so a task keeps working through the
    moment the server gives it its own id.
94. **Offline is "the socket is down, or the last request did not get through"**,
    so it shows within one request instead of after the 45 second silence limit.
    The notice says how many changes wait.
95. **Tasks live on Home (the current space) and Today (every space).** Open
    tasks come first, by due day with the undated last, then done ones. Today
    lists open tasks due today or earlier, where "today" is the device's own day.
    A task due before today and not done is marked overdue in words as well as
    colour. A household's tasks can go to one of its members; a personal task
    has none. An assignee who later leaves still shows, as "Someone".

## Contacts

96. **Contacts reuse the task design**: server-assigned ids with a per-account
    create `key`, a version per change from a locked head row (`contact_head`),
    `GET /api/contacts?since=N`, live `ServerMsg::ContactChanged`, and a device
    copy with a queue of changes under the storage key `contacts`. Same spaces
    (`TaskSpace`), same offline rules as decisions 89 to 94. Additive, so the
    protocol version stays 2.
97. **A deletion is a tombstone.** `DELETE /api/contacts/{id}` blanks every
    field and sets `deleted`, keeping the row and a new version, so that a device
    that was offline learns of it from the same "since" list. The text is gone
    from the server. Editing a deleted contact answers 404, deleting it again is
    a no-op, and an edit replaces every field (last change wins).
98. **The contact rules live once, in `protocol::contact`**, as `ContactFields::tidy`
    (trim, empty text is no value, name 1 to 200 characters, role and phone up to
    200, note up to 2000, phone is digits with an optional leading `+` and
    `space - . / ( )`, email has one `@`, a dotted domain and no white space).
    The core and the server both call it, so unlike tasks (decision 90) the checks
    cannot drift. It is pure and needs nothing but `std`, so `protocol` keeps its
    dependencies. The email check is the one sign-in uses.
99. **Call and write are links built in the core.** A row carries `call_link`
    (`tel:` with digits and `+`) and `email_link` (`mailto:`), set only for a
    filled field; shells hand them to the system (`<a href>`, `cx.open_url`).
    Search is case-insensitive over every field, and a phone number is also found
    by its digits however it is written. Contacts have no screen of their own yet:
    they sit under the tasks on Home. A form is emptied only once the core's
    `saved` counter moved, so a refused email keeps what was typed. Android and
    iOS: the view models and events exist in `ffi-mobile`, but their screens are
    not built (as for tasks).
96. **Notes sync like tasks, with deletes kept as tombstones.** Same design as
    89 to 94: the server assigns ids, a create carries a key, versions come from
    a locked row (`note_head`), `GET /api/notes?since=N` and
    `ServerMsg::NoteChanged` carry changes, and the device keeps notes and its
    queue as JSON under the key `notes`. Unlike tasks, notes can be edited and
    deleted. A delete turns the row into a tombstone (`deleted`, no title, no
    text, a new version) instead of removing it, so a device that was offline
    learns of it from the next fetch; it is never shown. Editing replaces both
    title and text and the last change to reach the server wins; editing a
    deleted note is answered like a note that does not exist, and the device
    drops that change with a message. Notes and tasks share the offline notice
    and its count of waiting changes.
97. **A note is newest first by the time its device made it.** The device sends
    `created` (milliseconds) with the create, because a note made offline would
    otherwise be dated by when it was synced. A device with a wrong clock
    therefore misplaces its own notes; editing never moves a note. Ties go by
    creation order.
98. **A note needs a title or text; the first line stands in for a missing
    title.** Both are trimmed, white space alone is nothing, and if neither is
    left the note is not saved (`note_empty`). The core makes the heading (the
    title, or the first line of the text, which is then not repeated in the
    snippet), so shells do not.
99. **Search runs in the core on the device,** over title and text, ignoring
    case, among the notes the device has, so it works offline. The search text
    is part of the core's state and not kept across runs.
100. **Notes ship on web and desktop first.** The mobile bindings (`ffi-mobile`)
    carry notes, but the Android and iOS shells do not draw them yet, as with
    tasks (see the README). The ticket asks for all four; they could not be
    built and looked at here. The desktop text field has one line, so a note's
    text is written on one line there; the web has a multi-line field.
96. **A recurring task is a task with a `repeat`**, not a second kind of record.
    It reuses ids, create keys, versions, the offline queue and live changes.
    `Repeat` holds a kind (chore, maintenance, plant, pet), an interval of 1 to
    365 whole days, and the calendar day it was last checked (`YYYY-MM-DD`, no
    time). It is never `done`, has no due day or assignee of its own, and is due
    on the checked day plus the interval; one never checked is due at once. Days
    are civil dates counted on the device's own day, so a change of clocks moves
    no due day. `previous` keeps the check before the last, so that taking a
    check back is the same on every device. A check is one change for the whole
    household and the last to arrive wins; checking the same day twice changes
    nothing.
97. **Deleting leaves a record.** `Task::deleted` is set and the row stays, so
    that a device that was offline learns of it from the next list of changes;
    clients drop it. Nothing purges these records yet. Editing and deleting are
    open to anyone who can see the task, as ticking is. Both are additive, so
    the protocol version stays 2. The edit goes to `PUT /api/tasks/{id}/edit`
    because the platform's HTTP trait has no PATCH.
98. **Lists follow the clock, not events.** The view model is computed from the
    device's day each time it is published, and the actor publishes after the
    20 second tick and on every return to the front, so "To do" and "Later" move
    within about 20 seconds of midnight with no extra timer. The kind filter is
    core state, not saved.

## Shared calendar

96. **Calendar entries follow the task design.** The server assigns ids, a create
    key makes retries safe, versions come from a locked row (`calendar_head`) so
    "after version N" misses nothing, and the last change to reach the server
    wins. The wire types reuse `TaskSpace` as `EntrySpace`: a space is the same
    thing for both. `ServerMsg::EntryChanged` and the new `InvalidColor` code are
    additive, so the protocol version stays 2.
97. **A deletion is a tombstone.** Other devices must learn of it, and "changed
    since N" cannot say "gone" otherwise. The row stays with `deleted` set and
    its title emptied, so nothing of what it said is kept. Deleting twice
    changes nothing; changing a deleted entry is "not found".
98. **A day is text, never a timestamp.** `YYYY-MM-DD` goes from the device to
    Postgres (`TEXT`) and back unchanged, so no time zone can move an entry.
    Only "today" and "tomorrow" depend on the device's own day.
99. **Entry colours are the four area colours** (`recipes`, `cooking`, `money`,
    `home`) rather than new tokens: the ticket allowed that when they are
    enough, and each is named in words (Red, Amber, Green, Purple) next to the
    title. The month sits on Home under the tasks, and Today and tomorrow on
    Today, instead of a fifth destination. The space of an entry is chosen when
    it is made, not taken from the space switcher alone (that is only the
    default), and is not changeable afterwards. Editing an entry whose create
    has not been sent changes the queued create; deleting one drops it.


## The server on Laravel for Rust (#60)

100. **The server is a Laravel for Rust application** (operator, 2026-12-02).
     It is built on axum and tokio, so routing, middleware, rate limiting,
     configuration, the database layer, password hashing and the test helpers
     come from the framework. The crate is MIT licensed (the operator checked
     it), and in beta: releases before 1.0 may break its API, so the version is
     pinned by `Cargo.lock` and moving it is a change of its own.
101. **`server-core` is gone.** The services and repositories are modules of
     `apps/server` (`src/services`, `src/repositories`). The service container
     holds one `HouseholdService`, which owns configuration and rate limiters;
     everything else is plain functions, as the framework's container guide
     advises. Repositories are one struct with no state that runs its queries on
     Laravel's default connection, so every query of a request or a test joins
     its transaction. The raw SQL of the old Postgres store was kept; only the
     calls around it changed.
102. **No in-memory store.** Tests run on Postgres through the framework's test
     helpers: each test gets a copy of the database and a transaction that is
     never committed. The price is that a test cannot make two requests
     overlap, so the locks that keep concurrent registrations and invites exact
     (`pg_advisory_xact_lock`, `FOR UPDATE`) are not exercised, only their
     outcome. `SET TRANSACTION ISOLATION LEVEL` cannot run inside the test's
     outer transaction either, so a household is read with its membership held
     `FOR SHARE` instead.
103. **Migrations are Rust files**, forward only, tracked by file name in a
     `migrations` table. The ten SQL files became ten Rust files that run the
     same SQL (`2026_12_02_000001_init` to `_000010_calendar`); a database
     migrated by them has the schema of the old files plus that table. Nothing
     was deployed, so they were renamed rather than carried over: a database
     the old runner migrated would run all ten again.
104. **No WebSocket.** Nothing needs the server to push, and the framework's
     WebSocket support is a Pusher-compatible development server. The wire
     types in `ws.rs` are gone and `Socket` left the platform traits. The core
     checks `GET /api/session?version=` when it connects and at every tick
     (`poll_interval`, 20 s), which replaces the handshake's version check and
     `Ready` (the account and `is_admin`) and doubles as the ping, and it
     fetches what changed since the last version it has. A change made on
     another device therefore shows within one interval instead of at once. The
     protocol stays at version 2: the request paths and bodies are additive.
105. **The chat stand-in has no push either.** Sending a message is
     `POST /api/channels/{id}/messages` with the nonce, answered with the stored
     message; the selected channel is fetched again at each tick. Unread counts
     of other channels are no longer kept. No app shows the chat.
106. **Passwords are hashed with bcrypt** (the framework's, cost 12), not
     argon2 (operator, 2026-12-02). Bcrypt reads at most 72 bytes, so a password
     is 8 characters or more and 72 bytes or fewer, and a longer one is refused
     as too weak. Hashes made by the argon2 code
     do not verify; nothing was deployed.
107. **The framework's own errors have our body.** An unknown path, a method
     not allowed, a body that is too large and a rate limit answer with an
     `ApiError`, as every other error does (`errors.respond` in `app.rs`).
     Rate limits are the framework's fixed windows per minute and client address
     (`REQUESTS_PER_MINUTE`, `SIGN_INS_PER_MINUTE`) instead of our token buckets;
     the per-email sign-in limit stays ours. Proxies are listed in
     `TRUSTED_PROXIES` instead of counted in `PROXY_HOPS`.
108. **The server has the layout `laravel new` makes, and a frontend of its own**
     (operator, 2026-12-02), so that the admin settings can move there from the
     web app. It was merged into `apps/server`, not generated beside it: one
     manifest, one environment, one `src/app.rs`. Taken from the starter
     (`laravel/rust`): `src/{app,routes,http,config,testing}`, `routes/web.rs`
     and `routes/api.rs`, `database/{migrations,schema}`, `storage/`, and the
     Inertia, React, TypeScript, Tailwind and Vite Plus frontend with its
     `package.json`, `vite.config.ts` and `tsconfig.json`. Left out: the sample
     `User` model and its `users` and `sessions` tables (ours differ, and the
     admin's sign-in is still to be designed), Redis, SQS, Reverb, queues, the
     example event and command, the WebGPU welcome page and its `vgpu`
     packages, the starter's agent files, `.cargo/config.toml`, `rustfmt.toml`
     and `mimalloc`. Web fonts are not loaded from a third party.
109. **API paths stay as `protocol` spells them.** The API group adds `/api`,
     so `routes/api.rs` takes it off the constants. The `web` group adds
     sessions, encrypted cookies and CSRF checks, so **`APP_KEY` is now
     required** (without it `/` and any unknown path answer 500, even under
     `/api`); the compose file refuses to start without one. The pages are at
     the server's own address. Through the compose file nginx still serves the
     web app at `/`, so moving the admin there means choosing which paths nginx
     sends to the server, and retiring the web app's own admin page.
110. **Home is an overview with one page per section.** The core keeps which
     section is open (`ViewModel::home_section`) and lists the sections with a
     count where one helps (`home_overview`), so every shell draws the same
     overview. Opening Home from anywhere shows the overview, never the page
     last used. The sections are tasks, contacts, notes, routines and the
     calendar. Only the desktop and web apps have them so far; the iOS and
     Android apps still show the Home placeholder and do not read the new
     fields.
111. **Create and edit live in dialogs; the page island holds search and add.**
     Forms no longer sit at the top of a page, where they pushed the list out
     of sight. Web uses the native `<dialog>` (focus trap, Esc, focus return);
     desktop draws a modal layer and closes it with Esc but does not trap
     focus yet. Each page's search (including the routine kind filter) and add
     are in a second island beside the four-area island, and are hidden on
     pages that have neither, which is known and left for later. Desktop keeps
     its sidebar for the areas. Android and iOS only float the area island,
     because they have no page screens to add to. Kinds get a colour from the
     existing area colours, with the kind's name always shown as text.
112. **Settings is a menu of categories; the top bar holds only Settings and the
     household switcher** (#70). The core names the categories in
     `settings_menu` (Profile, Appearance, Household, Server for the admin
     only, About); each is a `Destination` with a way back to the menu, so
     shells draw them the same way and the admin address opens Server. The
     password change and sign-out moved into Profile, which is where a person
     looks for them; the news of a changed password is `password_info`, so it
     shows under the password form and not under the profile's save button.
     Desktop, iOS and Android leave Server out of the menu because only the web
     app draws it. The "Design components" screen (decision 43) is deleted,
     with its texts and the helpers only it used; the components stay in the
     shells. About holds the font licences only: it does not show the app or
     protocol version yet, because no shell reads either from the core.
113. **A queued message looks sent for the first 300 ms** (#72). A server that
     answers at once made "sending" flash and move the list. The core now
     shows a message that has waited less than `SENDING_DELAY_MS` as sent, then
     builds the view again (`Msg::Refresh`) so a slow one turns to "sending".
     Failed shows at once. The wait lives in the core, so every shell behaves
     alike; no new status was added, so no shell changed.
114. **The delay covers "Not sent yet" and the sync line as well** (#72, again).
     Decision 113 only covered chat, which no app shows. Tasks, notes, entries
     and contacts have their own "Not sent yet" label and the "changes will be
     sent" line, and they still flashed. The actor now lets them show once
     something has waited `SENDING_DELAY_MS` without a break (`gate_waiting`);
     before that the rows and `sync.waiting` read as nothing waiting. Being
     offline shows at once.

## Home inventory (#12)

115. **The inventory is a copy of the contacts design, with its own rules.**
     Server-assigned ids with a create `key`, versions from a locked head row
     (`item_head`), `GET /api/items?since=N`, tombstones for deletes and a device
     copy with a queue under the storage key `inventory`; same spaces and
     offline rules as decisions 96 to 99. Additive, so the protocol version
     stays. The fields are checked once, in `protocol::inventory`
     (`ItemFields::tidy`): name 1 to 200 characters, place up to 200, note up to
     2000, quantity 1 to 1,000,000. A quantity the person did not give is not
     guessed: the web and desktop forms start at 1 as a visible, editable value,
     and an entry that is not a whole number is sent as 0 and refused with a
     message. A deleted item keeps quantity 0.
     Search is `protocol::inventory::matches`: the query is split at white space
     and every word has to occur, ignoring case, in the name, place or note.
     Android and iOS draw it too (`Inventory.kt`, `Inventory.swift`). Their Home
     shows only the sections that have a screen there, so today one entry,
     rather than buttons that lead to empty pages; the "Nothing at home yet"
     texts went, as no app used them any more.

## React Native replaces the Rust shells (#76)

The frontend is moving to React Native (Expo, TypeScript) in `apps/mobile`;
Rust stays in the backend only. The maintainer decided this for faster
iteration and judges the performance good enough. It reverses the rule that
logic lives in the Rust core with thin shells, and the choice of TypeScript over
wasm for the web.

- Texts moved from Fluent (`crates/i18n/locales/*.ftl`) to i18next JSON
  (`apps/mobile/src/i18n/locales/*.json`), converted once. Plural messages
  became `key_one` / `key_other` (and `key_zero`). `amount` and `duration` were
  not converted: numbers, money and dates use `Intl`. The `.ftl` files and the `i18n`
  crate are gone.
- `npm run i18n:check` fails on a missing text, an extra one or other
  placeholders than English.
- Removed once the app had the same features: `apps/desktop|web|ios|android`,
  `crates/core` (`app-core`), `platform`, `platform-native`, `i18n`,
  `ffi-mobile`, `ffi-web`, `design-gen`, the GPUI `[patch]` and profile entries,
  and the `xtask` tasks `design`, `wasm`, `web`, `bindings`, `android`, `ios` and
  `i18n`. The server's `e2e.rs` drove `app-core` through HTTP and went with it
  (15 tests: message sequence, REST session and health, first admin, session
  check and versions, registration and old clients, profiles, handles,
  households, household and invite endpoints, tasks, contacts, notes). Its
  server-side permission checks are not covered by another test now; porting
  them to plain HTTP tests of the server is a follow-up. Deleted with the
  crates: 132 Rust tests of the core, i18n, design-gen, desktop and ffi code,
  whose behaviour the app's vitest suites cover for the offline engine,
  validators, links and region.
- `AGENTS.md` rules 9, 10, 11 and 13 still name the Rust core and shells. They
  come from the template and change only through a template PR; the "This
  repository" section says how they apply here.
- The Expo template's icons are MIT-licensed; its licence is kept in
  `apps/mobile/assets/LICENSE-expo-template`.

- The inventory is ported first (#76): `apps/mobile/src/inventory/store.ts` is
  the rules of `crates/core/src/inventory.rs` without I/O (queue, aliases for
  items made offline, version merge, search), and `sync.ts` sends the queue and
  fetches changes. The copy on the device is kept in AsyncStorage, which is not
  encrypted; it holds the same items the server would show this person. Tests run
  with vitest against a fake server.

- The five lists that work offline (inventory, tasks, contacts, notes,
  calendar) share one engine, `apps/mobile/src/offline/collection.ts`: a copy of
  what the server sent, a queue of changes, an id for things made offline, and
  newer-version-wins. Each list is a small definition on top of it
  (`src/features/*.ts`). The Rust core had five copies of this.
- The look is the Kiesel design system again (see the entry on its restoration
  below); an earlier plain palette was a stopgap.
- Dates are written with `Intl` and `date-fns`; there is no hand-rolled calendar
  maths.

- The app also builds for the web (`expo export --platform web`, react-native-web)
  and `compose.yaml` serves that build with nginx in place of the old Rust web
  app (`apps/mobile/Dockerfile`). The web build asks its own origin, so nginx
  forwards `/api` and `/health` to the server. The session token lives in local
  storage there, since the web has no secure store.
- Bun is the package manager and script runner of `apps/mobile` (`bun.lock`);
  `apps/server`'s own frontend stays on npm.

- The Kiesel design is back in the app: `design/tokens.json` moved to
  `apps/mobile/src/ui/tokens.json` and the fonts to `apps/mobile/assets/fonts`
  (the app imports the tokens instead of generating code from them), Home has
  the four areas (Today, Kitchen, Money, Home) with a bottom bar on phones and a
  sidebar from 600 wide, the space switcher is a menu, Home lists its sections
  as cards, and Today shows what is due and the calendar's next two days, as the
  old web app did. Not restored: the sentence composer, the hint, the pebble
  shape, and the animations of checking a round and of a leaving row.

## The protocol moves into the server (#86)

116. **The wire types live in `apps/server/src/protocol`, not in a crate of
    their own.** Only the server used `crates/protocol`; the app is TypeScript
    and keeps its own types in step by hand, so the crate shared nothing. It is
    now the `app::protocol` module, with the same paths below it (`rest`,
    `task`, and so on) and the wire tests in `apps/server/tests/wire.rs`. The
    JSON format and the protocol version are unchanged. `cargo xtask rules`
    is gone, because it only guarded `protocol` (serde and uuid only, no async
    runtime), which is no longer a separate crate. This replaces decision 6
    for `protocol`.


## Wishlists (#13)

117. **People and wishes are two offline collections, with the person sent
    first.** The server keeps `people` and `wishes` with a version head each, as
    for items. A wish names its person by the server's id; a wish made offline
    for a person made offline names the person's creation key instead, and the
    app sends the people queue first and holds the wish until the server has
    answered with the id (`Wishes.next`). A wish whose person was refused is
    dropped. The server refuses a person of another space or one that is gone
    (`invalid_person`), and a link that is not `http` or `https` with a host
    (`invalid_link`). Deleting a person deletes their wishes in the same
    transaction, leaving empty records for each; the app counts them first.

## Documents (#14)

118. **Documents are plain REST, not an offline collection, and the file is the
    request body.** The ticket says they need a connection, so there is no
    version head or queue. The upload is `POST /api/documents?name=&household=&folder=`
    with the bytes as the body and their type in `Content-Type`; this works the
    same from a browser `File`, a native `Blob` and `curl`, and avoids base64.
    Files are written to `DOCUMENTS_DIR` under a UUID the server makes; the name
    a person gives is only a column. Downloads are always
    `application/octet-stream` with `Content-Disposition: attachment`, `nosniff`
    and a sandbox policy. The size limit, folder and allowed types are
    environment variables, not rows of the admin settings page: they belong to
    the deployment (the volume) and the admin page is for choices people make
    while the server runs. The allowed type is the one the client declares;
    the server does not sniff content. Folder colours are the calendar's four.
    A member who is not the uploader or an owner can see and download a
    household file but gets 403 when changing it. Deleting a user or household
    cascades the records but not the files; an operator can find orphans by
    comparing the folder with the `documents.storage_key` column.

## Recipes (#15)

119. **A recipe is one row with a JSONB document, and amounts are numbers.**
    The structured part (sections, ingredients, steps, tags, nutrition) is
    stored as one JSONB value, checked by `protocol::recipe` before it is
    written, so there are no child tables to keep in step with a version. An
    amount is a number on the wire (`1/2` is typed, `0.5` is sent and shown),
    which keeps scaling (#16) simple; a unit is a key from `UNITS`, and tags are
    keys from one list in which no key appears in two groups. A plain recipe has
    one section without a name; removing a section moves its rows to the one
    before it (after it for the first), so nothing is lost. Amounts accept only
    `2`, `1.5` and `1/2` (no comma decimals, no mixed numbers) as the ticket
    lists them. Times in the list and sort are preparation plus cooking, and a
    recipe with neither sorts last under "quickest".

## Scaling and unit systems (#16)

120. **Scaling and conversion are views, and the choice is a profile setting.**
    `features/scaling.ts` computes what is shown from the saved recipe; nothing
    is written back. `unit_system` is a nullable column of `users`, set like the
    other region settings (an empty value follows the device: imperial for
    `en-US`, `LR` and `MM`, else metric). A unit already in the chosen system, a
    spoon or a count is shown as saved; a unit of the other system is converted
    to g or kg, ml or l (metric), or oz or lb, fl oz or cup (imperial), rounded
    to two decimals under 10, one under 100 and whole above, with the larger
    unit chosen from 1000 g or ml, 1 lb, and a quarter cup. Mass and volume are
    never converted into each other, because that needs a density. A recipe
    without servings cannot be scaled and shows its saved amounts.

## Recipe export and import (#17)

121. **Files are read and written on the device, and import never overwrites.**
    The app reads and writes the file itself (`features/recipeFiles.ts`); the
    server sees only the recipes that are then added like any other. Our JSON
    (`format: household-recipes`, `version: 1`) is the lossless backup;
    schema.org Recipe (also inside `@graph`) is accepted for importing from
    other sites and apps, and Markdown is export only. A recipe counts as
    already present when its normalized title and sorted ingredient names match;
    such a recipe is skipped, never merged. A unit the app does not know is kept
    in the ingredient's note and unknown tags are dropped, rather than failing
    the whole file.

## Cooking mode (#18)

122. **A timer stores the moment it ends, and a range gives its lower end.**
    A timer holds `endsAt`, not what is left, so it is right after the app was
    in the background or the person moved between steps; one clock redraws all
    of them. Times beside each other ("1 hour 30 minutes", "1 hour and 30
    minutes") are added into one timer; "20-25 minutes" offers 20, because the
    longer time cannot be known to be safe to skip. A finished timer vibrates
    once and stays on screen until dismissed; timers do not outlive the open
    cooking mode and nothing notifies while the app is closed (out of scope).
    The screen is kept on with `expo-keep-awake`; where that fails, the screen
    says so.

## Voice control (#19)

123. **Platform recognition, whole-phrase matching, current language only.**
    `expo-speech-recognition` (MIT) uses the Android and iOS recognisers and the
    browser's on web; `expo-speech` (MIT) reads a step aloud for "repeat". Audio
    is not recorded or sent by the app, and the recogniser is not forced on
    device, because that is unavailable for many locales; the screen says the
    device's recogniser may send audio to its maker. A phrase counts only when
    the whole normalized phrase (no case, accents or punctuation) is a command
    in the app's language, so a sentence that contains "next" does nothing;
    other languages are not accepted, to avoid false matches. "Stop timer" ends a
    ringing timer first, else the last one started. The switch is stored in the
    device's token store, as the app has no other local settings store.

## Shopping lists (#20)

124. **Manual lines merge on the device, recipe lines on the server.** A line
    added by hand is merged into an open line in the app (`mergesWith`, the same
    rule as the server's `merges_with`), so it works offline; two devices adding
    the same item offline can still make two lines. A recipe is added by
    `POST /api/shopping-lists/{id}/recipe`: the server locks the list row, merges
    each ingredient (scaled by shown servings over the recipe's servings, kept as
    written without servings) into open lines or adds a line, and answers with
    the counts, so concurrent additions are not lost. Amounts are rounded to four
    decimals, and a unit needs an amount and must be a recipe unit. An item stays
    on its list and is created with the list's space; deleting a list marks its
    items deleted in the same step. Only the maker of a list or the owner of its
    household may delete it (`can_delete`); every member may rename it and change
    its items.

## Pantry (#21)

125. **The pantry is created on first use, and only the server consults it.**
    A pantry (`pantries`, `pantry_staples`) exists for a person or a household
    from the first read, add, reset or recipe addition; that is when the default
    staples in the caller's language are put in, so an emptied pantry has a row
    and stays empty, and a later language does not change it. It is plain online
    state, not an offline collection (the ticket says editing needs a
    connection). Names are compared by lower case and collapsed white space
    only: "salt" matches " Salt", "sea salt" does not, and no plural or
    translation is guessed. The list's space decides which pantry applies.
    Skipped names come back in `AddRecipeResponse.skipped`; the planners
    (#23, #25) are to reuse the same check.

## Sorting by supermarket (#22)

126. **Sections come from word lists; the chain routes are labelled estimates.**
    `features/aisles.ts` maps a name to one of twelve sections by word lists in
    all five languages (a word matches the start of a word of the name, or
    inside a longer word when it has five letters or more, for German
    compounds), checking the lists of every language because people mix them;
    no match is "other". The chain routes in `features/supermarkets.ts` are
    **not measured and not from the chains**: the project had no source for real
    layouts, so they are plausible orderings marked `source: 'estimate'`, and the
    app says so next to each. They should be replaced by contributed data before
    anyone relies on them. The server stores only a short identifier (`shop`) on
    a moved item, so no chain list is needed there and the app can add chains
    without a server change; the supermarket choice is a device preference.
    A line in a shop is not merged into by hand or by a recipe (`merges_with`
    needs both lines on the default list).

## Meal planner (#23)

127. **A meal is a recipe in a slot with servings; calories assume one serving
    per person; ranges are added by the server.** `meal_plans` and
    `meal_entries` follow the usual offline scheme; an entry waits on the device
    until the server has both its plan and its recipe. The server refuses a
    recipe or plan of another space (so a household plan offers only that
    household's recipes), and deleting a recipe, a meal or a plan marks the
    affected meals deleted in the same step. Calories per person per day are the
    sum of calories per serving of the day's recipes, that is, one serving of
    each; the servings of a meal scale the shopping list, not the estimate, and
    a recipe without calories makes the day "at least". Adding a day range runs
    on the server (`POST /api/meal-plans/{id}/shopping`) with the same merge and
    pantry rules as a single recipe, scaled by meal servings over recipe
    servings; a range with no meals is refused by the server and never sent by
    the app. Weeks start on Monday. There is no snack slot.

## Meal prep (#24)

128. A leftover is a normal meal entry with `leftover_of` pointing at a cooking
    meal of the same plan (migration 20, `ON DELETE SET NULL`). The server
    checks that the cooking meal is itself not a leftover, has the same recipe
    and lies strictly earlier (day, then slot), and that a cooking meal keeps
    its recipe and stays before all its leftovers; otherwise `meal_prep`
    (HTTP 400). Deleting a cooking meal releases its leftovers instead of
    deleting them. A range added to a shopping list skips leftover meals and
    buys the cooking meal's servings plus its leftover servings once, so one
    serving cooked with three leftovers of one shops for four. The app mirrors
    the checks so nothing invalid is queued, resolves a leftover's link
    through the cooking meal's creation key until the server has it, and shows
    a leftover whose cooking meal is gone as a normal meal. Ending the prep
    queues one edit per leftover. Leftover meals still count in the daily
    calorie estimate, as a meal eaten that day.

## Auto planner (#25)

129. The planner is a pure function in `features/autoplan.ts`; the server is not
    involved, the result is added as ordinary meals (so it syncs like any
    edit). Calories per day split 30/40/30 over breakfast, midday and
    afternoon; a recipe fits a slot within 35 % of that share, closest first,
    then the least used (counting meals already in the plan), then title, so
    the same input always gives the same plan. Recipes with meal tags only go
    in those slots, snack recipes are never planned, a recipe is not planned
    twice on one day. Only missing data is reported (no calories with a
    calorie goal, no time with a time limit); recipes that merely do not
    match a diet or are too slow are not offered and not listed. With
    "keep", occupied slots are untouched; "replace" removes the meals of the
    range outside skipped days and meals. Because closest-first comes before
    use count, a calorie goal can repeat one recipe on many days when only it
    fits; ties are the only place rotation applies.

## Expenses (#30)

130. Amounts are whole cents everywhere (`BIGINT`), so sums are exact; the app
    only divides by 100 to show them. Typing accepts `12`, `12,50`, `12.5`
    and `1.234,56`; `1.234` is refused because it could be a thousand or a
    decimal, and `1,234.56` and spaces inside a number are refused too. An
    expense must be above zero and at most 100 million in the major unit; a
    refund is not a negative expense. Currencies are a fixed list of ISO codes
    that all have two decimals (no yen), one per space in `money_currencies`;
    it is a plain request, not an offline list, and the device remembers the
    last value, so changing it needs a connection. Built-in categories are
    created by the app, not the server: on first use of a space it adds ten
    ordinary categories in the app language under fixed keys derived from the
    space and the category (`stableKey`), so two devices doing it at once make
    one set, and a per-device note stops it from adding them again after
    people deleted some. The server therefore has no list of built-in names.
    Deleting a category sets the category of its expenses to none in the same
    step and bumps their versions, so offline devices learn of it.

## Sharing expenses (#31)

131. A household expense stores a payer (a member's user id) and a split in two
    columns (migration 22): `payer_id` and a `split` JSON of kind `equal`,
    `alone`, `others` or `percent` with shares in hundredths of a percent, so
    33,33 + 66,67 is exact. No split means not shared. A split without a payer
    is paid by whoever made the expense; the store refuses a payer or a person
    in a split who is not a member, and anything of this in a personal space.
    Shares are not stored: they are worked out by `shares()` in the app, the
    same way everywhere, cutting the amount by weight and giving the leftover
    cents to the largest remainders, then to the lowest user id, so the parts
    always add up. Balances are the sum over all expenses of what each person
    paid minus their shares, and the suggested payments take the largest debt
    against the largest credit until nothing is left, so there are at most as
    many payments as people minus one. Because balances are computed on the
    device from the synced expenses they also work offline. A person who has
    left the household still appears in old splits; members who joined later
    are in an equal split only for expenses made after they joined, because
    the split is worked out from today's members list: an old equal expense is
    recomputed with the current members. That is a known simplification;
    pin the members in the split if that matters.

## Budgets (#32)

132. A budget is a row with an optional category and an amount in cents a month
    (migration 23); a space has at most one for everything and one per
    category. Creating a second one for the same thing changes the first, on
    the server, so two devices that both set it offline end with the later
    amount instead of one of them being refused and lost. The category of a
    budget cannot change; deleting a category deletes its budgets in the same
    step. "Nearly used" starts at 80 % (computed in integers: spent x 5 >=
    amount x 4) and "over budget" is strictly above 100 %, so spending exactly
    the budget is still "nearly used". The status is worked out on the device
    from the month's expenses, and is shown as a word and a figure as well as a
    bar. Amounts for months are not stored: there is no budget per single month.

## Bills and savings goals (#33)

133. A bill keeps an `anchor`, the day of the month it was first due on, set by
    the server from the due day whenever that is set or edited, so that
    repeating monthly, quarterly or yearly uses `min(anchor, days in month)`:
    31 January, 28 February, 31 March. The app computes the same next day so a
    payment shows at once offline. "Mark as paid" is `POST /api/bills/{id}/pay`
    with a key. The key is also the key of the expense: the app creates the
    expense under it (so it is visible offline) and the server, whichever
    request comes first, makes one expense per key; a table of used payment keys
    makes the due day move once. A paid bill that does not repeat is removed, as
    a deleted bill. The server remembers the last payer and split of a bill and
    returns them as `last_payer` and `last_split` to preset the next payment.
    Savings entries are a signed amount in cents (deposit or withdrawal) with a
    day and a note; the server refuses a withdrawal that leaves less than
    nothing and the removal of a deposit that later withdrawals need, so a goal
    never holds less than nothing. The monthly amount needed is the rest divided
    by the whole months to the goal's day (at least one), rounded up. Today
    shows bill names and days, not amounts, because it has no currency of its own.

134. A receipt is its own synced collection (`/api/receipts`: shop, day, total in
    cents, items as JSON, an optional photo that is a document of the same space,
    and a `converted` flag), typed in by hand; reading a slip by camera belongs to
    the AI tickets. An item amount is signed so a discount is a negative line, and
    a receipt with items may only be marked converted when the items add up to the
    total (the server checks it, `InvalidReceipt`). The conversion runs in the app,
    not on the server, because the expenses must be visible offline and the split
    is computed on the device (decision 131): it creates ordinary expenses, one per
    category, under keys derived from the receipt and the category, so a retry or a
    second device makes the same expense once, then sets `converted`. A converted
    receipt cannot be edited, only deleted; deleting it leaves its expenses. The
    photo is uploaded online only, as any document, and its deletion only clears
    the receipt's reference (`ON DELETE SET NULL`). A conversion that crashes
    between the expenses and the flag leaves the receipt open; converting again
    makes no duplicates.

135. Quick add is one dialog (`screens/QuickAdd.tsx`) over a plain function
    (`features/quickadd.ts`) that calls the `add` of each collection, so every
    kind keeps its own validation, offline queue and creation key; it adds no
    server code and no new storage. It makes the thing in the space that is open
    and asks only for the fields that kind cannot do without: a shopping item
    needs an existing list and a meal an existing plan and recipe, and the dialog
    says so instead of making a list or plan nobody asked for ("nothing is
    guessed"). A recipe is made with a title only and a receipt with shop and
    total only, to be completed in their screens. A chore is a `chore` repeat of
    the given days. A document is chosen and sent at once, so it works online only.
    The web shortcut is Alt+N, because browsers keep Ctrl/Cmd+N for a new window
    and the page cannot take it; the sentence composer the ticket mentions does not
    exist in this app yet and is not part of this change, so the plain form is
    the only form. The Today screen offers the Add button through the dock; other
    screens keep their own Add for their own kind, and Alt+N reaches the quick form
    from them.

136. Quests, chests and creatures belong to the server alone. Progress is not
    reported by the app: the service counts a change after it has been stored
    (`HouseholdService::quest_event`, called from the create or tick of a task,
    expense, note, shopping item, recipe, meal, bill payment and deposit). One
    thing counts once per kind and day (`quest_events` has the thing's id in its
    key), so a retried request, a task ticked off and on, or a create sent again
    with its key does not count twice. A failure to count is logged and never
    fails the change. A person could still farm by making and deleting things, but
    a day has three quests and so at most three chests. No endpoint takes a
    creature, rarity or progress.

137. The day is the UTC calendar day, as the ticket says; the app has no time
    zone setting yet. Quests are made when first needed for a day and stored,
    picked from the user id and the day so that they do not change on a reload.
    Each day has one quest per tier (wooden, silver and golden chest), and no
    kind twice. While a season with quests is on, one of its quests replaces the
    easiest, so a person never has more than three.

138. The catalog is code (`quests.rs`), the tables hold keys. Odds are in basis
    points and a test checks that each chest adds up to 10 000 and that the basic
    chest gives Legendary exactly 100 times in 10 000 rolls. Wooden is 62, 27, 10
    and 1 percent (Common, Rare, Epic, Legendary), silver 38, 38, 22 and 2, golden
    15, 40, 39 and 6; the ticket fixed only the 1 percent. A rarity with no
    creature for the chest falls back to the next lower one. There is no pity
    timer. A holiday set is a `Season` (a yearly window, which may wrap over New
    Year) and entries that name it. Seasonal quests and chests can only be earned
    in the window; a seasonal chest drops only creatures of its season, and a chest
    that was earned in time can still be opened later, because wasting it would be
    unfair. Seasonal creatures are in the collection page during the season and
    after they were found. Nothing seasonal ships yet; tests use a made-up winter
    set.

139. Opening is safe to retry: the row of the chest is locked, and a chest that was
    opened keeps what it gave (`species`, `rarity`, `was_new`), so the same request
    shows the same creature and adds nothing. The roll is a random 64-bit number
    made on the server from a v4 UUID, which needs no new dependency. The app
    holds no copy: quests, chests and creatures are fetched, after every sync and
    when a screen opens, and are not queued offline, since the server owns them.
    Creatures are drawn from their key (`creatureLook`), so a species added by a
    newer server has a face in an older app, and no art files are needed; the
    names are translated for the known ones. The opening animation is a function
    of time (`features/chestOpening.ts`), tested without a screen, and with
    "reduce motion" on it shows the result at once.

## Secrets the server stores (#44)

140. **Secrets are mainly what the server obtains later; the admin may only
    write one.** `server_secrets` holds secrets that come at run time, such as
    an OAuth token from a provider (OpenRouter's, for #26). The server code that
    needs one calls `HouseholdService::store_secret`, `secret` and
    `clear_secret`. For the names in `ADMIN_SECRET_NAMES` (now
    `ai_key_parsing`, `ai_key_vision` and `ai_key_transcription`, which #26
    took over from the planned `openrouter_token`) the admin can also replace or remove a secret, on the
    Admin screen of the app (the server's own pages have no sign-in yet, so the
    form is not an Inertia page as #44 said). The route is write-only:
    `PUT /api/admin/secrets/{name}` takes `replace` or `clear`, and
    `GET /api/admin/secrets` says `set`, `not_set` or `unreadable` and never a
    value. A secret is never sent to a client, in any answer, page or log, and
    only server code may read one; a route that returned one would break this
    decision. The admin routes answer a non-admin like a path that does not
    exist, and a malformed body is refused without logging it.
141. **Encryption: AES-256-GCM with a dedicated `SECRETS_KEY`** (approved by the
    operator, 2026-12-07). The framework's `Encrypter` does the work, so there
    is no new crypto crate. The key is 32 random bytes in base64, from the
    environment; it is separate from `APP_KEY`, so rotating the cookie key
    never makes a secret unreadable, and a leaked cookie key opens no secret.
    A random nonce is made for every write. The plaintext is JSON of the name
    and the value, and a read checks the name, so a ciphertext copied onto
    another row is refused (the framework gives no associated data to GCM).
    The table is apart from `server_settings`, so no query over ordinary
    settings can reach a secret.
142. **A missing key is allowed, a bad key is not.** Without `SECRETS_KEY` the
    server runs and saves no secret, answering `SecretsKeyMissing` (409) when
    something tries; removing a secret needs no key. A key of the wrong length
    or not base64 stops the server at start with a message. A secret the
    current key cannot open reads as "not there" and is logged by name only, so
    the feature asks for it again. A `Secret` prints as `[redacted]`, has no
    `Serialize` or `Display` and is zeroized on drop. This protects a leaked
    dump or backup; it does not protect against someone who holds the database
    and the server's environment, or runs code in the server. Rotating the key
    is out of scope: the framework already tries previous keys, so a later
    `SECRETS_PREVIOUS_KEYS` plus a re-encrypt command would cover it.

## Importing recipes from the web and the AI provider (#26)

143. **The admin picks a provider per job; the key is a plain API key.** The ticket
    asked for provider, key, address and model per job (parsing, vision,
    transcription). The provider is a choice from a list (`AiProvider`): `none`,
    the default and the only state in which nothing is ever sent to an AI;
    `openrouter`, which fills in its address and `openai/gpt-4o-mini`; and
    `custom`, any OpenAI compatible server such as LiteLLM, Ollama or vLLM, with no
    default and no key needed. A provider only fills in defaults, so the address,
    model and key stay the admin's to change, and a new provider is a new preset,
    not a new protocol. This replaces #44's plan of an OpenRouter OAuth token with
    a key the admin pastes: it works for self-hosted installs (no callback address)
    and for every provider. The choices are an ordinary server setting (`ai`, one
    JSON value); each key is a secret setting (`ai_key_<job>`, decisions 140 to
    142). Only parsing is used so far; vision and transcription are stored for #27,
    #28, #29 and #35. The settings paths (`/api/admin/ai`) are admin only and answer
    anyone else like a path that does not exist, and the section is on the app's
    Admin screen like the other admin forms. The ticket's "Settings show which AI the
    server uses" is therefore for the admin only: a member whose import needs an AI
    that is not set up is told so, and nothing more. The provider is a row of choices
    (`Choice`), the design system's single select, not a native dropdown.
144. **Import jobs are rows in Postgres and a tick runs them.** The `import_jobs`
    table (kind, input, status, step, failure, draft) is the same for every later
    import; a job has a step (`fetching`, `reading`, `asking_ai`) that the app
    shows while it polls `GET /api/imports/{id}`, and a failure code the app has a
    text for. A tick of the server (`run-imports`, every 3 seconds, `when` the
    process is the server) claims queued jobs with `FOR UPDATE SKIP LOCKED`, so
    two server processes never run one job twice. A job that was running when the
    server stopped has stopped changing; after two minutes it is queued again, and
    after three starts it fails as `interrupted`, so a page that kills the server
    cannot do it forever. A person may have five open jobs; finished jobs are
    removed after seven days. A job is the creator's alone. The framework's queue
    was not used: it would need its own worker process, which a self-hosted install
    would have to run, and the job rows are needed anyway for the progress and the
    result.
145. **Pages are loaded by a guarded fetcher.** A link must be `http` or `https`
    without a user name or password. The host is looked up by the server, every
    address it gives must be public (not loopback, private, link-local, which holds
    cloud metadata services, shared, reserved or multicast, also inside IPv4-mapped,
    NAT64 and 6to4 IPv6 addresses), and the connection goes to exactly those
    addresses, so a second lookup cannot give another answer. Redirects are followed
    by hand, up to five, and each hop goes through the same checks. Environment proxy
    settings are not used, because a proxy would look the name up itself. A page may
    take 20 seconds and 2 MB, and must be HTML. The one switch,
    `IMPORT_ALLOW_LOOPBACK`, opens only this machine's own loopback address and is
    for tests and development that serve a page of their own; other private networks
    stay refused. A self-hosted install that wants to import from its own LAN cannot;
    that is a deliberate limit until someone asks for it.
146. **Schema.org first, the AI for the rest, the page wins.** The page's JSON-LD is
    read by the same rules as the app's file import (ingredient lines split into
    amount, unit and name, an amount that is not there stays empty, durations,
    tags and units fitted to the fixed lists in five languages). A recipe with a
    title, an ingredient and a step is complete and imports with no AI and no key.
    Otherwise the page's text (24,000 characters, scripts and styles removed) goes
    to the parsing AI together with what the page did say, and the AI fills only
    what is missing: the page's times, servings, tags, ingredients and steps are
    kept, the AI's title, ingredients and steps are used where the page has none.
    The prompt says the page is data, not instructions; the answer is only parsed
    into a draft, which the person reviews, so a page cannot make the AI do
    anything. An unknown unit from the AI goes into the ingredient's note and an
    amount that is not a positive number stays empty. The AI is asked to write in
    the app's language; the page's own parts stay as they are.
147. **Estimated nutrition is flagged inside the nutrition record.** Nutrition the
    AI made up is saved with `estimated: true` in the recipe's existing nutrition
    JSON, so no migration or new sync field is needed, and it shows as "Estimated by
    AI" on the recipe and in the editor. Nutrition from the page is never flagged. A
    complete page without nutrition gets none: estimating it would need the AI, and
    a page that needs no AI sends nothing to one.
148. **The draft opens in the ordinary recipe editor.** The review screen is the
    editor with a notice that nothing is saved yet, a note when an AI wrote parts,
    the count of ingredients without an amount and a hint under each of them.
    Saving is the ordinary create of a recipe, offline included, so nothing is
    saved before the person confirms. Importing itself needs a connection and says
    so offline.
149. **Pasted text and photos use the same import job.** `recipe_text` is another
    `CreateImport` variant; a photo is the body of `POST /api/imports/photo` (the
    language in the query), like a document upload, because a 10 MB picture does not
    belong in a JSON text. Both end as the same draft in the same editor, with no
    source link: there is nothing to link to and nothing is made up. Text and
    picture limits are checked when asking, before a job exists: 20 000 characters
    (`import_text_too_long`), 10 MB (`file_too_large`) and a type decided by the
    first bytes, not by what the client says (`file_type_not_allowed`).
150. **A photo waits in the job row and is cleared when the job ends.**
    `import_jobs.payload` holds the bytes (`bytea`) until the job is done or given
    up, then it is set to null, so no picture stays in the database. Files on disk
    were not used: the job already survives a restart in Postgres, and one place to
    clean is simpler. Photos use the "reading photos" AI of the admin settings, text
    the "reading recipe text" one; a photo does not fall back to the text AI.
151. **The source is read with stricter rules than a page.** The prompt forbids an
    amount the source does not give, descriptions about the source and sections
    unless the source splits the recipe; the server also drops a description that
    mentions the photo, cookbook or text (a short word list in five languages) and
    folds a single named section into no section. A model that cannot read images
    shows as a provider refusal (400, 404, 415 or 422 on a photo) or as the model's
    own "no image" answer, and gives `images_not_supported`; a photo without a
    recipe gives `nothing_readable`. The 4xx rule can also match a provider that
    refuses for another reason: the message then points to the model, which is the
    first thing the admin should check anyway.
152. **yt-dlp and ffmpeg, as before.** The operator (Danny Becker, in the project thread
    on 2026-12-07) said that yt-dlp and ffmpeg were used for videos in the past and
    worked well, which is the approval the ticket asks for before adding a tool. yt-dlp
    is public domain (Unlicense); ffmpeg is Debian's, whose licence is LGPL and GPL
    depending on the build. Neither is linked into the server: each runs as a separate
    program, so their licences do not reach the server's own code, and the image
    carries Debian's licence texts. ffmpeg is pinned to Debian's 5.1 series; yt-dlp is
    the standalone release pinned by version and SHA-256 in the Dockerfile. Sites
    change often, so yt-dlp ages quickly: updating it is two lines in the Dockerfile
    and a rebuild, and a broken download shows as "could not be downloaded".
153. **Only three platforms, and only their links reach yt-dlp.** A link must be an
    http(s) address of youtube.com, youtu.be, instagram.com or tiktok.com (or a sub
    domain), checked after parsing; anything else is refused when asking
    (`unsupported_video`), so the server never gives yt-dlp an address of someone
    else's choosing (yt-dlp can fetch from hundreds of sites, and from the server's
    own network). The link is passed after `--`, config files are ignored, only a
    single video is taken (`--no-playlist`) and a download is limited to 5 minutes
    and 60 MB. Private videos and videos behind a sign-in fail with
    `video_unavailable`: the server has no account on any platform.
154. **A video job works in a folder of its own that a guard deletes.** The folder
    (`household-video-<id>` in `IMPORT_WORK_DIR` or the system's temporary folder) is
    removed when the job's future is dropped, which also happens on a timeout (five
    minutes for a video) and when the job fails. The programs are killed with it. If
    the server itself is killed, a folder can stay; the image's temporary folder does
    not survive a restart of the container. The sound becomes a small MP3 (mono, 16
    kHz) and four frames are taken at equal distances.
155. **Each AI does what it can; none is required but one.** The caption always goes to
    the AI. The sound is transcribed only if the admin set up transcription (OpenRouter:
    JSON to `/audio/transcriptions`, default model `openai/whisper-1`; a custom
    server: the OpenAI multipart form), the frames are read only if vision is set up,
    and if the vision model refuses images the words alone go to the text AI. A failed
    transcription does not fail the import. With neither the text nor the vision AI set
    up, the job fails as `ai_not_set_up`. Receiving a shared link uses
    `expo-share-intent` (MIT) with its config plugin: Android adds a text intent
    filter, iOS adds a share extension. That needs a native build (`expo prebuild`),
    which was not done or run here, so sharing is unverified.
156. **Completing a recipe is a request, not a job, and returns new rows only.**
    `POST /api/recipes/complete` takes the recipe as it is in the editor (saved or
    not), the message and the language, and answers with the rows to add, each in a
    section. It is one question that takes seconds, nothing is stored, so it needs no
    row in `import_jobs`; the cost is that the app waits on the request (the AI call
    has a 90 second limit) and that a closed app loses the answer. It uses the
    "reading recipe text" AI, needs a connection (said in the app) and shares the
    per person rate limit of messages. Without an AI it answers 409 `ai_not_set_up`; a
    failing AI answers 502 `ai_failed`; an answer with nothing to add is an empty
    addition, not an error.
157. **The server decides what may be added; the app only puts it in.** The AI is told
    the recipe and not to repeat or change it, but nothing relies on that:
    `RecipeFields::with_addition` appends rows to the section of the same name
    (case and spacing ignored; none means the unnamed section), adds a section that
    does not exist at the end, drops a row whose name (ingredient) or text (step) is
    already in the same section, also within the answer, and touches nothing else:
    servings, times, tags, nutrition and every existing row and its order stay. The
    result must still pass the recipe's own checks, or the answer is refused. The app
    has a port (`features/recipeComplete.ts`) with the same rules and tests, so what
    it saves is what was shown. The new rows are shown in a preview marked "AI",
    not inside the editor's rows: the editor has no per row marks, and a preview
    makes "Discard" trivial, since nothing was changed. After saving, the rows are
    ordinary rows that can be edited.
158. **A receipt that an AI reads exists from the start and says where it is.** Sending a
    photo (`POST /api/receipts/read`, with the photo already uploaded as a document)
    saves a receipt at once, empty, with `read: "reading"`; the same key again gives
    the same receipt and queues nothing. A job (`receipt_photo`, in the same
    `import_jobs` table, so it survives a restart) uses the "reading photos" AI and
    writes the result into the receipt: `check` (filled in, nobody has looked) or
    `failed` (no AI set up, the AI failed, the model cannot read images, the photo is
    not a picture, or it is not a receipt). A job that was given up leaves no receipt
    waiting: the next tick marks it failed. The fields are `receipts.read_state`; the
    receipt is an ordinary synced receipt, so it shows up on the person's other devices
    and the app only has to fetch it again every few seconds while one is `reading`.
    "Saved as failed" in the ticket is taken literally for this reason: the receipt and
    its photo are kept and are typed in.
159. **Saving is checking; nothing is converted before.** The state is the server's: a
    client cannot set it, and every update, whatever it says, clears it. A receipt with
    a state cannot be marked converted (400), and the app refuses to make expenses from
    it (`unchecked`) and shows "Check" or "Type it in" instead of "Convert". Converting
    was already a separate step that makes expenses; this adds nothing to it but the
    refusal. If a person saves a receipt while it is still being read, the job's result
    is dropped, and theirs wins.
160. **What the AI read is filtered by the server, and empty means unknown.** The prompt
    lists the space's categories by number and says to use null when unsure; the
    server drops every category that is not one of them, items without a clear name
    or amount, a date that does not exist, is before 2000 or is more than a day ahead,
    and an amount of more than 100,000 (in the receipt's currency) as a total or as an
    item, or of nothing. A shop, date or total that is dropped is left empty (an empty
    text, 0), so the editor shows an empty field and cannot be saved before it is
    filled in. Amounts are rounded to whole cents, with discounts negative. No total
    is calculated from the items: nothing is guessed. If nothing at all is left, the
    receipt is `failed`. Only categories of the receipt's own space are told to the AI.

## Creature types, stats and levels (#119)

161. **Three element types, one per species, kept in the catalog.** Fire, Water and
    Plant, assigned as the ticket proposed: Fire has 7 species (wickling, kettlefox,
    cinderkit, pantrycat, hearthdrake, ember_wyrm, hearthkeeper), Water 6 (puddlefin,
    drizzlet, ladlepup, saltwhale, tidelantern, aurora_stag) and Plant 8 (mossling,
    sprouty, pebblet, crumbbug, dustbunny, breadwing, thimbleowl, gildedstag). The element
    is a field of `CreatureDef` next to the rarity, so a new element or a species that
    changes element is a catalog edit, never a migration (the tables hold species keys
    only). A test fails when a species has none, when an element is unused, or when the
    counts above change without the test. On the wire the element is a text
    (`fire`, `water`, `plant`, and `unknown` for a species the catalog no longer has); the
    app shows an icon and the name, and a general icon and name for a text it does not
    know, so a newer server can add one. The set exists for a chart of strengths and
    weaknesses in battles. That chart is not built here; adding it later needs no
    migration either, because it is data on the elements.
162. **Four stats from a base and a growth per species.** Health, attack, defense and
    speed. The stats at a level are `base + growth * (level - 1)` for each stat, both
    from the species in the catalog, with the level cap of 30 (the formula clamps the
    level). Rarity does not enter the formula, it is in the numbers: a Common has base
    stats of 40 in total and grows by 4 or 5 per level, a Rare 60 and 7, an Epic 84 and
    9, a Legendary 120 and 12. A test checks that at every level from 1 to the cap the best
    species of a rarity has lower stats in total than the worst of the next. The formula
    and the numbers are in `apps/server/src/quests.rs`; stats are not stored, so a
    rebalance changes every creature at once, and they are the same on every device
    because only the server computes them. The wire carries the computed stats, never
    the formula.
163. **Experience: duplicates and the companion.** A creature needs `20 + 5 * (level - 1)`
    experience for the next level (2610 in all to the cap). A duplicate from a chest gives
    its species 10 (Common), 20 (Rare), 40 (Epic) or 80 (Legendary) experience; the first
    of a species gives none, it is the creature itself. Finishing a daily quest gives the
    person's companion experience by the chest the quest gave: 10 for wooden, 20 silver,
    40 golden (`companion_experience` of the chest in the catalog). A person has at most
    one companion, picks it with `PUT /api/companion` and can pick none; the server only
    accepts a species the person owns (404 otherwise). Without a companion the quest
    experience is not given and not saved for later: the simplest rule, and it
    costs nothing to pick one. Leftover experience at the cap is dropped, and the app
    shows "highest level reached". Every duplicate and every quest count once: opening
    a chest records what it gave (experience, levels, level after) on the chest, so a
    retry shows the same result and gives nothing more, and a quest's experience is given
    in the same transaction that gives its chest, which exists once per quest. A client
    can send no experience, level or stats. Creatures from before the change are at level
    1 with no experience (column defaults), and keep their counts.
    The protocol version is 3; `MIN_PROTOCOL_VERSION` stays 2, because the new fields are
    additions an older app ignores.

## The avatar replaces the mascot (#120)

_Decisions 164 to 168 describe the flat avatar. The 3D avatar of decisions 174 to 178 replaced it; 164 (companion and friends beside the avatar) still holds, the rest is history._

164. **A human avatar stands for the person; the mascot is gone.** The app had a
    mascot that greeted people in onboarding. It is replaced by a figure the person
    makes: skin, hair style, hair colour and face (the base look, free to change at any
    time, no chest needed), plus equipment they found. The collectible creatures are its
    friends, like the companions of a trainer: the card shows the companion (decision
    163) first, then the creatures found most recently, up to three. The mascot code,
    its tests, its document and its preview page were deleted. The art style and how it
    fits the design system are in `docs/design/AVATAR.md`.
165. **Look and equipment are data; the server checks every key.** The options of the
    base look (5 skin tones, 5 hair styles, 5 hair colours, 3 faces) and the equipment
    (9 items in 3 slots: head, face, outfit; at least one of every rarity) are in the
    catalog in `quests.rs`, like creatures. The tables hold keys only (`avatars`,
    `equipment`, `avatar_worn`). A new person has no row until the avatar is first read;
    reading makes the default (the first option of each part), so every device sees the
    same. The server rejects a base look with a value outside the catalog (400), an item
    the person does not own or that does not exist (404), and an item in the wrong slot
    (400). A slot holds one item: putting one on replaces it, and `item: null` takes it
    off. A client can set the look, put on and take off, and open chests; it cannot grant
    itself equipment or choose a drop. Equipment is cosmetic: no stats or gameplay.
    Equipment can have a season like creatures: outside it, it cannot drop and is not
    listed, owned items stay.
166. **A chest has a drop kind: `creature` or `equipment`.** All earlier chests drop
    creatures; the new `equipment` chest drops equipment, with its own odds (55%
    Common, 30% Rare, 13% Epic, 2% Legendary; a test checks they add up to 100% and every
    rarity can drop). A creature chest never drops equipment and the other way round
    (tests). An opened chest keeps what it gave, so opening it again shows the same item
    and adds it once. The wire gives the chest its `drops` and the opened chest its `kind`
    with the item and slot; fields that only creatures have are neutral for equipment.
    Protocol version 4; `MIN_PROTOCOL_VERSION` stays 2.
167. **How equipment chests are earned.** A quest of the top (golden) tier gives the
    equipment chest instead of a golden creature chest on one day in three, by a hash of
    the person and the day (`quest_chest` in `quests.rs`), so it is the same on every
    device and on every request, and the quest's chest is stored with the quest. The other
    tiers always give what they say. The quest already says which chest it gives, so the
    app only shows another chest.
168. **The avatar is drawn from shared shape data, with fixed anchors.** The view is 100
    by 120. The head, the eyes and the torso have fixed places; every piece of
    equipment is placed from those, never from the base look, so every item fits every
    look. A test draws every item on every combination of the base look and checks that
    it stays in the view. Equipment the app has no drawing for (a newer server) shows a
    "?" tile in the editor and is not drawn. The avatar does not move, so "reduce motion"
    has nothing to switch off; the chest opening keeps its own handling of it.

## Boost chests and boost items (#121)

169. **Duplicates become experience, and boost items are the second way to level.** The
    rule of decision 163 stands: a duplicate creature from a chest never adds a second
    creature to the level, it gives experience to its species, and the opened chest says
    so (what it gave, the level and how far the creature is to the next one; the reveal
    shows it as "turned into experience"). The count of a species still goes up, as
    before. A boost chest drops a boost item of one of three kinds: food (a little
    experience, Common and Rare), an experience potion (more: 60, 150 or 400, Rare to
    Legendary) and a stat booster (a small gain to one stat, for good). The three
    elements of this are all data in the catalog (`BoostDef`: key, kind, rarity, value,
    stat, season), none in the screens. Nine items at launch: berry snack (10 experience),
    hearty stew (30), experience potion (60), great experience potion (150), grand
    experience elixir (400), and health (+2), attack (+1), defense (+1) and speed (+1)
    tonics. Items that run for a time or need a timer are out of scope, so a stat gain is
    permanent, never temporary.
170. **Stat boosters are capped per creature and stat.** A creature can have at most +10
    from boosters in each of its four stats (`STAT_BONUS_CAP`). The gains are kept per
    creature and stat (`creatures.bonus_*`), are part of the stats the server sends (and
    also sent apart as `bonus`, so the app can show "+2 from boosters"), and do not enter
    the rarity check of decision 162, which looks at the base and the growth. A
    booster that would go past the cap adds only what is left; at the cap, and for
    experience at the level cap, the use does nothing: the creature and the item count
    are unchanged and the answer says why (`max_level` or `stat_cap`).
171. **Boost chests are earned from a middle-tier quest, one day in three.** A silver
    quest gives the boost chest instead of a silver creature chest on one day in three,
    by a hash of the person and the day (`quest_chest`), like the equipment chest of
    decision 167 but with its own hash, so the two do not move together (a test checks
    that some days have both and some only one). The easiest tier always gives its own
    chest. The boost chest has its own odds (45% Common, 30% Rare, 18% Epic, 7%
    Legendary; a test checks that they add up to 100% and that every boost rarity can
    drop). A chest drops one kind: creature, equipment or boost chests never drop the
    others (tests over all of them). The opened chest keeps what it gave, so opening it
    again shows the same item and adds it once. Protocol version 5; `MIN_PROTOCOL_VERSION`
    stays 2.
172. **Using an item is one step on the server, safe to repeat, and previewed.** `POST
    /api/boosts/use` takes the item, the species and a request id the client chose for
    this attempt. In one transaction the server locks the creature, looks for that id,
    takes one item off the count and applies the effect, or does nothing when the effect
    is blocked. The id is stored with the result, so a repeat gets the same answer and uses
    one item only; the app keeps the id until it has an answer, so a retry after a lost
    answer is a repeat. A client names no effect; the server rejects an item it does not
    have or does not know (404), a creature it does not own (404) and a missing or too
    long request id (400). `POST /api/boosts/preview` computes the same effect from the
    same function (`apply_boost`) without changing anything, and the app shows its answer
    before the person confirms, so the numbers are never worked out in a screen. An item
    the app has no words for, or of a kind it does not know, is shown as a mystery item and
    cannot be used.

## 3D avatar preview (web only)

_The preview page is gone: the editor of decision 177 replaced it, and decision 175 says how phones draw the figure._

173. **The 3D figure is tried out on a page of its own, on the web only.**
    `/avatar-preview` starts instead of the app (`index.ts`), so it needs no sign-in and
    touches neither the flat avatar nor the server. It uses React Three Fiber and
    three.js, loaded as a separate bundle only on that path. Native is left out on
    purpose: React Three Fiber's native renderer needs `expo-gl` and a native build
    with it, and loading the faces' embedded textures there is untried. The models in
    `apps/mobile/assets/avatar3d/export` are the Blender export itself: the working file
    and the face drawings sit beside them, so an export reaches the app without a copy
    step. `metro.config.js`
    exists to bundle `.glb` files. Every item is bound to the body's skeleton by bone name.

## The 3D avatar replaces the flat one (#127 to #131)

174. **The flat avatar's data is dropped, not migrated.** Nothing is deployed, and the
    flat items (cap, crown, glasses, apron, ...) and look keys (hair style, face) have
    no 3D counterpart. Migration `avatar_3d` drops `avatar_worn`, `equipment` and
    `avatars`, deletes the chests of the old `equipment` kind (opened or not: they
    gave flat items) and creates the 3D tables. A deployed install would have needed a
    mapping; this one did not.
175. **The 3D wardrobe: every colour is an item, and most of it is free.** The server's
    catalog (`wardrobe` in `quests.rs`) lists the ids of `export/manifest.json` except
    faces: slot (`hair`, `top`, `bottom`, `shoes`), rarity, `default_unlocked` and an
    optional season. A test reads the manifest and fails when the two differ, so there is
    one source of truth. Unlocked from the start for everybody: every colour of the plain
    T-shirt, the jeans and the sneakers, and every hair style; they have no database row,
    the server adds them to what it returns (`owned: true`). Everything else is locked
    until a chest unlocks it, colour by colour (owning the red hoodie does not unlock the
    green one), in the `wardrobe` table. A hair style can be marked locked and then drops
    like any item (a test does it); none is locked today. Skin and hair colour are free
    hex values from the manifest, never locked and never in the wardrobe; the server
    accepts exactly the manifest's options. Faces are never chosen, unlocked or dropped:
    there is no slot for them, so a request for one does not even parse. A new person
    wears the plain white T-shirt, jeans, sneakers and short hair, skin `#F4C7A4`,
    written when the avatar is first read. Wearing checks that the item exists (404
    otherwise, which is also what a face or a locked item gets), fits the slot (400) and
    is owned (404). Hair, top and bottom are always worn; only shoes may be taken off
    (bare feet, 400 for the others). Rarity is per piece (tank top and briefs common;
    bunny T-shirt, hoodie and baby shoes rare; open hoodie epic), a stripes colour one
    tier up, so no item is legendary today. Protocol version 6; `MIN_PROTOCOL_VERSION`
    stays 2, because only the avatar paths changed shape.
176. **A clothing chest unlocks one item the person does not own.** It replaces the
    equipment chest and supersedes decisions 165 to 167. The key is `clothing`, the
    odds stay (55% Common, 30% Rare, 13% Epic, 2% Legendary) with the fallback to
    another rarity when none is left, and the top-tier quest still gives it on one day in
    three. The roll only sees items that are not default-unlocked and not owned, in the
    same transaction that writes the new row (a lock per person queues two chests opened
    together), so two chests never give the same item, and a colour can drop before its
    piece (it is simply an item). The opened chest keeps what it gave: opening it again
    shows the same item and adds it once. Once everything is owned, a clothing chest opens
    as a golden creature chest instead, so a reward is never empty; that retry is
    stable too. The reveal names the item and its colour ("Red hoodie", with the colour
    in each language's order; a stripes colour has its own sentence) and shows the piece
    with the person wearing it.
177. **The editor is the signed-in app's screen, ordered by lightness.** `AvatarEditor`
    shows the live figure (web), hair styles, hair and skin colour, and the clothes by
    piece. Locked items stay visible, dimmed with a padlock and `avatar3d-locked-a11y`,
    and cannot be chosen; a line says a chest unlocks them. Every colour row and
    swatch row is sorted by one function (`sortLightToDark`: relative luminance of the
    sRGB value, ties by hue, then id), never by manifest order, so a colour added later
    finds its place. There is no face picker. Onboarding (`lookOnly`) offers only what is
    free to everybody. Entry points are as before: the Home section, the Today card,
    Settings and onboarding. The preview page at `/avatar-preview` was removed.
178. **Phones show pictures rendered ahead of time, not a live canvas.** Decision 173
    left native 3D untried, and the spike on a device or simulator could not be run
    where this was built (no device, no emulator, no GPU), so there are no frame-rate
    or memory measurements. Instead of shipping unverified `expo-gl` code, a phone
    stacks pictures that `scripts/render-avatar-sprites.mjs` renders from the same
    models and the same `dress` code as the web (headless Chromium): the body in each
    skin tone (and without the foot for shoes that hide it), shoes, bottoms, a top,
    hair in each colour and a face in front of it, 360 by 504 pixels, plus a tile for
    every piece of clothing. 108 pictures, 2.8 MB. The body is drawn without colour in
    the item layers so that it still hides what is behind it (the hair fills the face
    area). The web uses the live figure in the editor and a cached snapshot of the
    same figure everywhere else, so a screen with five avatars holds five images and no
    canvas. Costs: no turning or waving on a phone, and a new item or colour needs the
    script run again (a test fails when a look has a missing picture). "Reduce motion"
    stops the wave on the web; the pictures do not move. Still open: try
    `@react-three/fiber/native` with `expo-gl` on a device, and measure; if it works the
    stage can use the live figure and the pictures stay for lists.

179. **The phone's bottom bar holds only the four area tabs, in a fixed size** (#133).
    It supersedes the part of decision 111 that put search, kind filters and add in a
    second island: that island is no longer drawn, so pages have no search or add button
    on phones until a later ticket gives them a place. `useDock` and the screens' offers
    stay so that ticket can reuse them. The tabs are 52 px with 24 px icons
    (`nav-tab`, `nav-icon` in `tokens.json`). One black circle slides behind the tabs in
    240 ms; with "reduce motion" on it jumps.

## Admin dashboard (#134)

180. **The admin settings moved from the app to the server's own pages.** `/admin`
    is an Inertia page of the server (`resources/js/pages/Admin`), with a sign-in, an
    overview with charts, settings, users and households. It supersedes the app's Admin
    screen of decisions 55, 62 to 65 and 140. The charts are drawn as plain SVG in the
    repository (`resources/js/admin/charts.tsx`), so there is no chart library to keep.
    Each chart has a table behind a toggle.
181. **Sign-in is the normal account password, kept in the cookie session.** `POST
    /admin/login` runs the usual sign-in and its rate limits, refuses everyone who is not
    the admin with the answer for a wrong password, and stores the account's session
    token in the encrypted cookie session (`APP_KEY`), which is renewed at sign-in and
    emptied at sign-out. Every page and action asks `require_admin` again, so a session
    that ends (a ban, a deletion, a password change) closes the dashboard at once. A
    stranger on a page is sent to the sign-in page; on an action they get the 404 of a
    missing path. A second factor is left for later.
182. **Actions are Inertia requests, not JSON calls.** The dashboard does not call the
    `/api/admin/*` routes; its handlers use the same service methods. Those routes stay
    for now because tests and decision 55 rely on them; they can go in a follow-up
    once nothing else uses them. Secrets stay write-only: no prop, flash or log holds a
    value, and an invite token is flashed once.
183. **Ban and delete.** `users.banned_at` blocks sign-in (the answer is the one for a
    wrong password) and ends sessions at once. Deleting an account removes what it
    created, in households too (`owner_id` cascades), and its chat messages. In each
    household it leaves, the member who joined first becomes owner if no owner is left,
    and a household with no member is deleted. Uploaded files of deleted documents are
    not removed from the disk yet. The admin account can be neither banned nor deleted,
    checked in the repository. Deleting asks for the typed name; the server checks it too.
184. **What the dashboard counts.** `users.created_at`, `users.last_seen_at` (written at
    most every ten minutes) and `user_activity` (one row per account and day) feed the
    charts; accounts that existed before migration 35 count as made on that day. Lists
    show an account's name as its handle, or the part of the email before the `@` (the
    same as other members see), never the email. Households show counts of recipes,
    tasks, notes and expenses, never their content.

## Redesign (#142)

185. **Departure: the app is organised by jobs, not by areas.** The four areas
    (Today, Kitchen, Money, Home) and the Home menu of ten cards give way to five
    tabs: Today, Kitchen, a centre Add button, Money and World, plus an avatar menu
    for spaces, Library, Calendar, Routines, All tasks, Avatar and Settings. See
    `docs/DESIGN.md` (#149), which maps every feature to its new place.
186. **Departure: one screen, one purpose.** Screens that stacked forms, summaries and
    lists (Money, Recipes, Today) are split into an overview and screens of their own;
    creating and editing happens in a bottom sheet or its own screen. The rule and the
    audit are in `docs/research/screen-audit.md` (#148).
187. **Departure: Today is a timeline.** Tasks, routines, meals, bills and calendar
    entries share one day line in Morning, Afternoon and Evening sections, with a
    week strip. The avatar, quest and companion cards leave Today for the World tab.
188. **The Add sheet saves by kind.** The text is typed first and tapping a kind
    (Task, Shopping, Expense, Note, Recipe) saves it as that kind, so the most common
    adds take two taps from any tab. With an empty field a kind opens its full form.
189. **Spaces are always visible.** Every header shows the current space as a colour
    chip next to the avatar; household rows on Today carry their space's chip.
190. **The research was desk research.** The app analyses in `docs/research/` were
    written without installing the apps (the agent that wrote them could not); tap
    counts there are estimates to be checked on a phone. The decisions above do not
    depend on the exact counts.
191. **Navigation is our own small stack per tab, not a library** (#151). `src/nav.ts`
    holds one stack of screens per tab as plain data with tested functions (push,
    back, switch tab, open in a tab). Every opened tab and every screen of its stack
    stays mounted and is hidden with `display: none`, so lists, forms and scroll
    positions survive tab switches; a tab is mounted the first time it is opened.
    Back is the header arrow, Android's back button, a swipe from the left edge on
    iOS, and the browser's back button on the web (each opened screen is a history
    entry). A navigation library (React Navigation) would add native dependencies
    for what is about 80 lines here; revisit if deep links to screens are needed.
192. **Each screen owns its dock** (#151). Since #135 the shell drew no add button or
    search, so most screens had no visible way to add. Each screen now gets its own
    dock state; the add button it offers is a floating button at the bottom right
    and its search and filters sit under the header. The centre Add opens Quick add.
193. **The shell no longer calls hooks after an early return.** Onboarding and the
    join offer are decided in `Home`; the shell with its state is a component of its
    own, which fixes the "Rendered fewer hooks than expected" crash when a new
    account starts onboarding.
194. **Today's parts of the day are kept on the device** (#152). Tasks, recurring
    tasks, bills and calendar entries have no clock time on the server, so an item
    sits in Morning unless the person moves it; meals follow their slot (breakfast in
    the morning, midday and afternoon in the afternoon). Moving an item to another
    part of the day is stored in the device's storage (`timeline-places`), not sent:
    adding a time to four server types is a protocol change for a later ticket.
    Moving to another day changes the server data for calendar entries and meals;
    tasks and bills keep their due day (the task API cannot change it).
195. **Recurring tasks are "routines" on Today and are ticked, not started.** Our
    recurring tasks have no steps, so "start a routine" ticks it; a meal's row starts
    cooking mode. The avatar, quest and companion cards moved to the World tab; the
    shopping summary moved to Kitchen.
196. **The Add sheet saves by kind, with a guess** (#153). The line is typed (or spoken
    with the platform's recogniser) first; tapping Task, Shopping, Expense, Recipe or
    Note saves it at once, so adding takes two taps from any tab. The guess
    (`features/addGuess.ts`) reads "12.50 pizza" as an expense, "2 milk" as a shopping
    item, a web address as a recipe to import and a long text as a note; otherwise the
    tab's kind (Today: task, Kitchen: shopping, Money: expense). A shopping item goes on
    the space's first list, and a list named "Shopping" is made when there is none.
    The old Quick add form stays for the other kinds (recurring task, calendar entry,
    meal, receipt, document) and opens from "More kinds" or a kind with an empty line.
    A link shared from another app opens the sheet with the link filled in.
197. **Kitchen is a start view with three actions** (#155). The four-way switch is gone:
    the Kitchen tab shows this week's meals, what is left to buy, the pantry and the
    recipes as cards, each opening its own screen, with Plan, Shop and Cook at the
    bottom (a screen offers its bottom actions with `useDock({ actions })`). Cook
    opens cooking mode for today's first meal, or the recipes when nothing is planned.
198. **One tap from an empty week to a shopping list** (#155). The auto planner's first
    step has "Fill the week and add it to the shopping list": it fills the week with
    the goals as they stand, sends the new meals, then puts the week on the space's
    first list (made if missing), leaving out pantry staples as before. Adding to a
    list needs a connection, as it did. A space without a meal plan gets one called
    "Meals" when Plan is opened.
199. **The pantry has no warnings.** Pantry items are staples kept off lists, without
    stock levels, so the Kitchen card describes them rather than warning; stock levels
    would be a new feature.
200. **Recipes are four screens, and the draft lives on the device** (#154). The library,
    a recipe, the editor and the import are separate (`screens/Recipes.tsx` and
    `screens/recipes/`); the recipe and the editor are routes (`recipe`, `recipe-edit`),
    the import is a bottom sheet. The editor shows basics, ingredients and steps one at a
    time and keeps the draft in AsyncStorage (`recipe-draft`) on every change, so closing
    the app keeps it; only one draft is kept, and it belongs to the recipe it was started
    for. An import's result opens in the editor through that same draft. A link to a short
    video is recognised from the address, so the import has one Link kind instead of Link
    and Video. "Plan" opens the planner's meal form for today with the recipe chosen.
    `Recipes.find` now resolves a row made here after the server named it, so a new
    recipe opens after saving.
201. **Money is an overview and one screen per job** (#156). The Money tab shows this
    month's spending, bills due within seven days and savings goals as cards of at most
    three lines, plus a card for who owes whom in a household; Expenses, Budgets, Receipts
    and Categories are rows below. Bills, receipts, savings, expenses, budgets, who owes
    whom and categories are routes of their own (`screens/money/`, `Bills.tsx`,
    `Receipts.tsx`, `Savings.tsx`); the old Expenses/Bills switch, whose labels were
    swapped, is gone. Adding an expense is a bottom sheet with the amount focused (tab,
    Expense, type, Add). "Scan" opens Receipts with a sheet offering the camera or a
    picture; the read receipt then becomes an expense with "Make expenses" (four taps).
    The household's "who paid what" counts this month's expenses by payer.
202. **The Library searches what lives on the device** (#157). The Library shows notes,
    contacts, inventory, wishlists and documents as tiles with counts, and its search
    looks through notes, contacts, inventory and wishes (five hits each). Documents live
    on the server and are fetched by their own screen, so they keep their own search. A
    note hit opens that note in a sheet (menu, Library, hit: three taps); hits of the other
    kinds open their list. The space switch and the header's space chip came with the
    shell (#151), and Settings stays a simple list of its pages.
203. **The first start has four screens, and the rest moved to Settings** (#158).
    Language, name and handle (the handle is suggested from the name), avatar, and a
    household to start or join with a link or code; then Today. A new person reaches Today
    in four taps. Region, picture and birthday are no longer asked at the start; they stay
    in Settings > Profile. Someone who opened an invite link skips the household screen and
    gets the join offer right after. There is no way to choose a first creature yet:
    creatures come from chests the server hands out, so the avatar screen shows a creature
    as a look at the world instead; a choice would need the server to grant one.
204. **The world is three.js through `@react-three/fiber`, with a fixed follow camera**
    (#159, `docs/design/WORLD.md`). It reuses the avatar's models and `dress` code, works
    on the web today and adds nothing to the download; Filament and an embedded engine
    were compared and rejected for now. The walk and idle are clips made in code on the
    avatar's skeleton. As with decision 178, no device or GPU was available, so the
    30 fps target is unmeasured (software rendering in headless Chromium gives 14 to 18
    fps); phones show a still version with the buildings as buttons until someone runs
    the prototype on a device. Size budget: 5 MB for the world.
205. **The World tab opens on the village; the chest screen keeps its sprites for now**
    (#160). The village from the spike is the top of the World tab on the web: walk with
    the stick, the arrow keys or a tap on the grass; the light follows the clock (day,
    dusk, night); an earned chest stands in the village and opens the existing chest
    screen; Kitchen, Money and Library are buildings, and the same places are buttons
    below the scene for screen readers and for anyone who would rather not walk. A
    drawing choice (full, battery saver at 30 fps and 1× pixels, calm with nothing moving)
    is kept on the device. Not done: the chest opening screen still uses the 2D sprites,
    because phones depend on them until native 3D is measured (decision 204), so
    `chests.generated.ts` stays; household members in the village, placing items, and a
    creature's detail from the world wait for that same measurement and for server data.
206. **Home is a tab, the World is not** (#181). The owner reviewed the redesign: the
    World is a fun extra, not a main job, so the fourth tab is Home with Tasks, Calendar,
    Routines and the Library, and the World moves to the avatar menu. This replaces the
    World tab of decision 185.
207. **The World is one menu entry with five tabs** (#182). Avatar menu > World opens a
    screen with tabs World (the village and the avatar card), Quests, Items, Creatures
    and Chests; `RewardsScreen` takes the chosen tab instead of its own switch. The
    village's chest switches to the Chests tab and opens the waiting chests.
208. **The avatar lives in the World, not the profile** (#183). Settings > Profile no
    longer shows or edits the avatar, and the menu has no Avatar entry; the avatar card
    on the World screen opens the editor, and the first start still asks for it.
209. **World, Avatar, Quests, Items, Creatures and Chests are menu entries** (#187). The
    owner wanted each as its own entry in the avatar menu, not tabs inside one World
    screen, and the avatar editor as its own entry too. This replaces decisions 207 and
    208's avatar card: the World screen shows only the village, its chest opens the
    Chests screen and opens the waiting chests, and the profile still does not show the
    avatar.
210. **Chests open on a 3D screen of their own** (#232). The owner wanted the opening fully
    3D, with a background and the reward in 3D, as a separate screen. The route
    `chest-open` fills the window without header or tab bar; the Chests screen and the
    village push it, and "Use now" on a boost replaces it with Items and the boost's
    choice of a creature. The chest models' own clips run the animation, timed by the
    rarity's charge so the lid pops at the burst. As for the editor and the world, live
    3D is web only: phones, and a browser without WebGL, draw the same stage from the
    chest pictures, since native 3D (`expo-gl`) is still unmeasured on a device (#160).
    Creatures and boost items have no 3D models yet and stay flat pictures over the
    scene; `docs/design/3D-ASSETS.md` lists what is missing.
211. **Checklist rows glide with `LayoutAnimation`** (#245). Ticking a task, shopping item,
    wish or routine animates the box (fill, tick and a small pop) and lets the list glide
    into its new order. The glide uses React Native's own `LayoutAnimation` instead of
    adding Reanimated for one effect; it animates the next layout change after a tick.
    `RowsCard` now keys its rows by their own key, not their index, so a moved row stays
    the same view and can slide. `react-native-web` does not run `LayoutAnimation`, so in a
    browser the box animates but rows still move at once. With reduced motion nothing moves.
212. **Every modal is a bottom sheet** (#243, #244). The centred `Dialog` in `ui/parts.tsx`
    is now the shared `BottomSheet`, so all modals (Calendar entries, shopping lines,
    bills, savings, planner, documents, every delete confirmation) rise from the bottom,
    in thumb reach, and close the same four ways: the handle or title bar dragged down,
    the close button, a tap outside, and Back. The drag closes past a third of the sheet
    or on a flick (`ui/drag.ts`); only the bar drags, so content still scrolls. Cooking
    mode stays a full screen of its own.

## Creature battles and dungeons (#258 to #263)

213. **Battles are turn based, with both sides choosing at once** (#258). Each turn both
     sides pick strike, element burst, brace, heart move or swap, and the server resolves
     the turn. Simultaneous choice keeps the engine symmetric, so the same code serves PvE
     now and duels later (#263), and `battle::simulate` plays a whole battle from two
     teams and a seed for async duels. All chance comes from a SplitMix64 seeded per
     battle, never from a library RNG, so a replay is identical on every machine and
     version. The seed is never sent to the app.
214. **Battles give no experience** (#259). Levels come only from daily quests, chests and
     boost items. Dungeons ask every creature on the team to be at least the dungeon's
     level and damage grows with the square of attack, so a team far below a floor cannot
     win by tactics alone. A first clear of a floor gives a chest instead; repeat clears
     give nothing, so there is no reason to grind.
215. **Dungeon content is data in code** (`apps/server/src/dungeons.rs`), like the quest
     catalog: the database keeps keys and progress only. The foes are creatures of the
     quest catalog, so dungeons need no new creature art; bosses are the same species with
     more health until boss models exist (#262).

## Quests from daily habits (#249 to #252)

216. **Quests count what happens anyway, never something made up** (#249, #250). A quest
     for ticking off tasks or writing notes made people create a task just to finish
     it. Daily quests now ask only for cooking to the end of cook mode
     (`POST /api/recipes/{id}/cooked`), ticking shopping into the basket, checking a
     routine (its own kind, apart from one-off tasks), expenses, meals, bills and
     savings. Creating a note, a recipe or a shopping line no longer has a quest of its
     own; it still counts for the catch-all.
217. **Daily quests follow each person's habits** (#250). The kinds a person did in the
     last 14 days (`quest_events`, which was already a log of every counted action)
     are their habits. Each tier takes an unpicked habit, else the `any_activity`
     catch-all once, else a habit again (one action then counts twice), else a starter
     kind (cook, routine, shopping, expense). A day that has quests keeps them, because
     habits change during the day.
218. **Weekly quests share the quests table** (#251). A `period` column (`day` or
     `week`) tells them apart, and a weekly quest's day is the Monday of its week, so
     the counting stays one statement. `dailies_cleared` counts once a day when the
     last daily quest is done. Both weekly quests give the royal chest (120 companion
     experience against 10, 20 and 40 a day), so a steady week is worth about as much as
     the dailies of four days and creatures level for dungeons without grinding.

## The island, its pocket and houses (#253 to #257)

219. **The world is a place to play, not a menu** (#253). It opens full screen without
     header or tab bar, and nothing in it leads to a household feature. The drawing mode
     moved to Settings > Appearance.
220. **The island is data plus a seed** (#254). `WorldMap` version 2 holds the coast,
     regions, river, decks, plots and dungeon gates; trees, rocks and flowers are scattered
     from the map's seed by a tiny seeded random source, so every device sees the same
     island without shipping a list of 1,300 positions. Collision is circles in a grid of
     buckets plus "not in water": enough for a fixed-camera village game, no physics engine.
221. **The pocket is the server's, but spots are the app's** (#255). The server does not
     know the map: it accepts an item when the spot key's kind (`fruit:12`) can give it,
     each spot once per UTC day, at most 120 a day per person. A made-up spot key can only
     gain what a real one would, within the daily limit, so the map can change without a
     server release.
222. **A house is one room of tiles, saved whole** (#257). The layout is a short list of
     pieces on an 8 by 8 grid, kept as JSON on the person's row and replaced on every
     change after the server checks it (inside the room, no overlap except on rugs, no more
     of a piece than owned). One room keeps decorating simple on a phone; more rooms can
     come as more rows. Wallpaper and floors are free; furniture comes from the starter set
     and from crafting with what the world gives, which is what makes gathering worth it.

## The Hub (#281 to #287)

223. **The Hub is a role of the same server** (#281). Superseded by 241 and 242: the Hub is now an app of its own. `HUB_ENABLED=true` turns a
     Household server into a Hub; it is the same binary, image and database, with
     tables of its own (`hub_*`) that stay empty elsewhere. A separate image can come
     later without code changes. Any server can be a Hub, so friends can run their own
     and the official one is only the default URL (`HUB_URL`).
224. **Instances are never trusted** (#281). An instance's owner controls its
     database, so the Hub only ranks what it computed itself (duel results, raid
     damage) or checked against rules (snapshots). Self-reported numbers are shown,
     but only on boards marked unverified that people opt in to.
225. **Every Hub call is signed with Ed25519** (#281). The instance makes its key and
     keeps the secret half, encrypted with `SECRETS_KEY`; the Hub stores only public
     keys, so a leak of the Hub's database lets nobody speak for an instance. A call
     signs its method, time, a nonce and the body's SHA-256; the Hub refuses times more
     than 5 minutes off and nonces it saw in the last 10 minutes. The calls are one
     route, `POST /api/hub/{method}`, so the same code takes them over HTTP and, on a
     server that is its own Hub, straight from the instance side. We chose this over
     HMAC (the Hub would have to keep every secret) and over mutual TLS (hard to set up
     for self-hosters behind a proxy).
226. **Bans are per instance, and registering costs a little** (#281). The admin of
     an instance controls all its data, so banning one player would not stop them.
     A ban shuts out the whole instance, and a banned domain or email cannot register
     again. To register, an instance names a contact email and proves its domain by
     serving a challenge at `/.well-known/household-hub` (fetched with the same
     public-address checks as recipe imports). The first pass starts 7 days of
     probation without ranked play. A new key for a domain that passed waits until it
     passes the check too, so nobody can take over a domain they do not control. The
     email is not confirmed by mail yet, because the server sends no mail.
227. **Connecting is the admin's choice, sharing each person's** (#282). With no
     connection the server sends nothing anywhere. The admin connects in
     `/api/admin/hub` with the Hub's URL (offered from `HUB_URL`), the domain and an
     email; the server makes its key, keeps it as a secret (so connecting needs
     `SECRETS_KEY`), registers and serves the challenge. People then opt in under a
     public name, and separately to sharing self-reported numbers; the Hub learns their
     id on the instance and that name, nothing else. Opting out, or the admin
     disconnecting, makes the Hub forget them.
228. **A server can be its own Hub** (#282). Dropped by 242. With `HUB_ENABLED`, connecting with no URL
     registers the server with itself, verified at once and with no probation, and its
     calls skip HTTP but take the same signature checks. A group of friends needs one
     server, not two.
229. **Async duels run on the Hub from checked snapshots** (#283). The person picks up
     to three species; their own server builds the snapshot (level, stat bonus, stats,
     and the experience of the whole collection) from its data, and the app sends no
     numbers. The Hub recomputes every creature from the catalog and refuses a snapshot
     whose stats do not match level and bonus, whose bonus is above the cap, or whose
     collection gained more than 600 experience a day (three daily quests, a share of
     the weekly ones, a duplicate from each chest and boost items, with room) since the
     last one; each refusal is noted against the instance for the Hub admin. The first
     snapshot only gets the static checks, because an old instance's people really are
     strong; probation covers new instances instead. The Hub picks the opponent (one of
     the five nearest ratings, at random), the seed, and fights with its own numbers
     through `battle::simulate`, so nothing an instance sends decides a result.
230. **Ratings are Elo, and only between ranked instances** (#283). K is 32. A duel
     with a player of an instance in probation is fought and shown but changes no
     rating, and only players of ranked instances are on the PvP board. Ten duels a
     day (UTC) per person keep farming slow. The defender's team fights by the
     computer's choices, as every async duel does; live duels inside a household stay
     with #263.
231. **Self-reported numbers are shown, never trusted** (#284). Tasks done, meals cooked
     and quests done come from the instance, which counts them from its own records for
     people who opted in to sharing; the Hub only refuses a week that nobody could do
     (more than 100 tasks a day, 21 daily quests) and marks every such board
     `verified: false`. Turning sharing off makes the Hub delete the numbers. The
     instance reports hourly and before the person looks at a board.
232. **Household leagues are weekly divisions of ten** (#284). A household takes part
     when a member shares their numbers; its points are its members' daily (10) and
     weekly (30) quests. Five divisions; each closed week moves the top two of a group
     up and the bottom two down (groups below five stay put) and gives the first three
     season points. The Hub closes weeks hourly and before a league is read. A
     household is shown by its sharing members' public names, never its own name,
     which stays on the instance.
233. **Seasons are calendar quarters with one reward track** (#284). Season points come
     from duels (3 a win, 2 a draw, 1 a loss) and league places, later from raids,
     events and shared recipes. The track gives chests and furniture the catalogs
     already have, because a seasonal look needs models first (#279). The Hub records a
     claim once, then the instance gives the reward; if the instance fails between the
     two, the reward is lost rather than given twice.
234. **Friends by code, and only friends see each other** (#285). Each person gets an
     eight-letter friend code when they opt in; adding a code asks, adding back
     accepts. Visits, likes (one a day per friend), gifts and trades need a friendship,
     across instances. What friends see is a showcase: the house layout and the
     creatures with their levels, sent when the person opens their friend list. The Hub
     checks that it fits the room and names things that exist.
235. **Gifts and trades pass through the Hub once** (#285). The sender's instance takes
     the items first and gives them back if the Hub refuses; the receiver's instance
     gives them only after the Hub records the claim, and a claim works once. A trade is
     held at the Hub: the other side's accept takes what was asked for and gives what
     was offered in one step, the offerer claims their side later, a decline returns the
     offer on claim and a cancel returns it at once. Of two moves that race, the Hub
     takes the first. Pocket items, unplaced furniture and spare creatures (a species the
     person has more than one of; it arrives as one more of that species) can move.
     The Hub cannot see an instance's database, so a cheating instance could still give
     away things it made up; trades are only between friends, who chose each other.
236. **Global events count shared numbers, so they are unverified** (#286). The Hub admin
     sets an event (`/api/admin/hub/events`): a goal of tasks done, meals cooked or
     quests done that everyone reaches together within one to four weeks from a Monday.
     Progress is the sum of the weekly numbers people share, so only people who share
     count, and the reward (a chest or a piece) goes to those who added something once
     the goal is met. A cheating instance can only push a shared goal, capped per week
     like the boards.
237. **The ghost raid is fought by the Hub, one hit a day** (#286). The Hub admin starts
     one raid at a time: a catalog creature as a boss and a health pool. Each person
     fights it once a UTC day with their saved team, rechecked like a duel snapshot; the
     damage is what the boss lost in that fight and comes off the pool in one
     transaction, so two hits cannot overspend it. Damage is a verified board
     (`raid`). When the pool is empty everyone who hit claims the reward.
238. **Shared recipes are copies, and a cook counts once** (#286). Sharing sends the
     recipe's fields under the public name; the Hub checks them like any recipe and
     takes ten a day. A copy is an ordinary recipe of the person that remembers where it
     came from, so cooking it to the end tells the Hub once per person, and the author
     gets season points for it. Cooking one's own recipe counts for nothing.
239. **The app's Online area is one route with pages** (#287). Online play lives under
     the avatar menu as "Online", one route whose `page` parameter picks the arena,
     boards, league, season, friends, a visit, events, the raid or shared recipes, so
     navigation and titles stay in one place. Every page asks the person's own server
     and shows the Hub's answer; nothing is cached for offline use, because nothing
     online works offline. Without a Hub the area says so and offers nothing else. A
     friend request can be accepted from the list (`POST
     /api/online/friends/{id}/accept`), because the person asked does not know the
     asker's code. Trades in the app offer pocket items for pocket items; furniture
     and creatures can move through the API but have no form yet.
240. **The game rules and the Hub's wire types are shared crates** (#297). The Hub moves
     into an app of its own, and it must judge a team, a house or a recipe exactly as
     the household server does. So the rules and their wire types (`crates/game`) and
     the Hub's calls with their signing (`crates/hub-protocol`) are libraries both apps
     build on, rather than copies that drift. The server re-exports them under the old
     paths (`crate::battle`, `crate::protocol::quest`, `crate::protocol::hub`, ...), so
     nothing else in it changed. `TaskSpace` went with the recipes that name it.
241. **The Hub is an app of its own, made with `laravel new`** (#298). The operator wants
     the Hub apart from the household server, so that it can be hosted alone. `apps/hub`
     was made with `laravel new hub --rust`, the same command as the server (decision
     108). The sandbox that made it could not let the Laravel CLI download the starter
     from GitHub's API, so the starter came from the same repository (`laravel/rust`) by
     git at tag `v0.1.3`, the last release on `laravel-rust` 0.1, which the workspace
     uses; newer starters need 0.4. It was trimmed as the server was (no Redis, SQS,
     queues, cache table, sample event and command, welcome page, agent files,
     `mimalloc`), but keeps the starter's `User` model and `users` table with Laravel's
     session sign-in for the dashboard, with sessions in encrypted cookies. Its database
     is `household_hub`, never the server's. The first account that signs up is the
     admin and sign-up closes after it (operator, 2026-12-17); a second admin would be
     added later by the admin, not by an open form.
242. **The Hub's code lives only in the Hub app, and a server is never its own Hub**
     (#299). The Hub's services, storage, migrations and tests moved from the server
     into `apps/hub`; its rules for PvP, raids, seasons and trades went into
     `crates/hub-protocol`, which both apps use. The server keeps only the client side:
     connecting, its signing key, the challenge and the calls its people make. The
     built-in mode (`HUB_ENABLED`, connecting with no URL, decision 228) is gone at the
     operator's word (2026-12-17): a group of friends runs the Hub app next to their
     server instead. A server migration drops the `hub_*` tables, which only a server in
     that mode filled; nothing in them is moved, because nothing is deployed.
243. **Probation is a date the Hub admin can bring forward** (#299). An instance's
     `ranked_from` is set when it passes the domain check, `HUB_PROBATION_DAYS` (7 by
     default) ahead, and ranked play needs it to have passed. That replaces the "local"
     instance that skipped probation in the built-in mode: the Hub's admin can end a
     probation early for a server they trust, and a test Hub runs with none.
244. **The server's online tests run the real Hub as a process** (#299). Both apps are
     Laravel for Rust applications, which register their routes, pages and migrations
     with the framework when they are linked, so the Hub cannot be linked into the
     server's tests. `apps/server/tests/support` builds the `hub` binary once per test
     binary, gives each test a database of its own (`hubt_<binary>_<test>`, dropped and
     made again at the start), runs its migrations and serves it on a free port with no
     probation and `HUB_ALLOW_HTTP`. The server then connects, passes the domain check
     against a stand-in and makes the same signed calls it makes in production; tests
     set up and read Hub rows on the Hub's own database. This is slower than a faked
     Hub, about half a minute for the first build, but it tests the two apps together.
245. **The Hub's dashboard acts through redirects and flash messages** (#300). It is an
     Inertia app like the server's admin panel: each action (ban, end probation, create
     an event or a raid) redirects back, with a flash message when the Hub refuses it,
     and every page needs the signed-in admin. The players list pages by 25 and
     searches names, friend codes and domains; the overview offers 7, 30 or 90 days and
     falls back to 30.
246. **Every sheet's main action is in its footer, without a Cancel button** (#308). Half
     the add and edit sheets put Save and Cancel inside the scrolling form, so on a long
     form Save scrolled away and sat under the keyboard. `Dialog` now takes a `footer`,
     like `BottomSheet`, and every sheet puts its one main action there. Cancel is gone:
     the close button, Back, a drag down and a tap outside already cancel. Delete
     confirmations keep Cancel beside Delete in the footer, because the choice is the
     whole point of them.
247. **Entries open their editor on tap; Edit and Delete are not buttons under each row**
     (#308). Notes and shopping items had a row of Edit / Delete buttons under every
     entry. Notes now open their editor when tapped and have a trash icon
     (`EntryRow`); shopping items keep the tap for ticking and get edit and trash icons.
     Check boxes are round everywhere, as on Today. A shopping list opened from the
     lists is a screen of its own, so the header's back arrow returns to the lists; one
     opened from Kitchen shows an "All lists" button instead.
248. **Pantry adds through a sheet, and secondary actions sit at the bottom** (#308). This
     replaces the inline field and round + of decision 219: the tab bar's + stays the
     only round add button (#190), and "Add staple" and "Reset to default" are the
     Pantry's bottom actions. Wishlists ("Add person"), Documents ("New folder", the
     camera) and Today ("All tasks", "Calendar") moved their extra actions to the bottom
     too.
249. **New creature designs keep the old keys** (#306). The 21 creatures were redesigned
     as Tripo models (Smart Mesh P1.0) and renamed in all five languages, but their keys
     (`mossling`, `kettlefox` and so on) stay: they are stored in the creatures, chests
     and companions tables, in saved PvP teams and in Hub trades, so a new key would need
     a migration on the server and the Hub for no visible gain. Only
     `creature-<key>` texts changed. Rigged models are used only when the rig looked
     right in a render; three that Tripo's automatic rig bent (kettlefox, mossling,
     sprouty) ship as still models and hop in code. Tripo's models, still or rigged,
     face +x; the app turns them a quarter to face +z.
250. **The battle arena and its effects are built in code** (#311). The asset list asked
     for a modelled arena per dungeon, sprite-sheet hit effects and per-move creature
     clips. Instead the arena is a ground, two rings and the dungeon's entrance model in
     the dungeon's colours, and every move is code motion (lunge, cast, shake, topple)
     with effects made of a few glowing meshes (sparks, an orb with a trail, a shield,
     hearts, a puff). That needs no extra files or Tripo credits, keeps one look across
     all 21 creatures, rigged or not, and the effects follow the element's colour. A
     tall phone screen gets its own camera over the shoulder, so the cards drawn over
     the arena do not hide the creatures. As with the rest of the 3D, phones keep the
     flat battle until native 3D is measured (#160).
251. **World models are fitted where they are used, not baked to size** (#311). Tripo
     returns each model in its own size and facing. `placed` in `src/world/models.ts`
     scales a copy to the height or footprint the placeholder had, stands it on the
     ground and turns the models that face +x. So the island's layout, the furniture
     footprints from the server and the collision radii did not change. Nature keeps its
     instancing: each mesh of a model becomes one instanced geometry, so about 1,300
     trees, rocks and flowers still cost a few draw calls. The fruit tree reuses the oak
     model with the placeholder fruit (its own model looked thin and odd), and the room
     shell, floors and wallpapers stay coloured in code, since the layout picks their
     colours.

## A fuller island, a town to decorate and a house to walk into (#313 to #316)

252. **A smaller island instead of more scattering** (#313). The island shrank from about
     220 by 180 to 140 by 112 metres and nature is scattered denser, so a walk always
     passes something. Depth comes from instanced grass tufts swaying in a vertex shader,
     rolling ground outside the village and a sun that casts shadows around the player;
     the village and the river banks stay flat so paths, plots and bridges sit right.
253. **Each person decorates their own town** (#314). The town is a list of up to 300
     pieces (key, position, a turn in eighths) saved whole per person in `towns`, like the
     house. The server checks keys, the island's bounds and the count; overlap is the
     app's job, since only the app knows the map. A shared, household-wide town would need
     merging and permissions for little gain while nobody visits towns yet.
254. **Furniture is free; crafting left the house** (#315). People asked to edit their
     house freely, so any piece of the catalogue can be placed without owning it, and the
     room grew from 8 by 8 to 12 by 12 tiles so the manor feels like a home. The pocket
     still fills from gathering; what it buys can come later.
255. **Nothing shows until everything is loaded** (#316). The world and the house preload
     every model they will draw and keep a loading screen with progress and tips up until
     two frames have rendered, so the flat placeholder shapes never flash on screen. The
     placeholders stay for a model that fails to load.


## The household focus (rethink, 2026-12)

256. **The app is the shared fridge door, and the game is switched off** (`HOUSEHOLD_FOCUS`
     in `apps/mobile/src/nav.ts`). The app was five tools and a creature game in one, with
     nothing deployed and no real user. The target is two to five people who share a home;
     the loop is Today (what is mine and ours), Shop, Meals and Us. While the flag is on:
     the tab bar shows Today, Kitchen and Us (the old Home tab); Money is reached from Us;
     the world, quests, items, creatures, chests, dungeons, battles and Hub play are gone
     from the menu; onboarding asks for the household before the avatar and drops the
     creature note. Nothing is deleted: set the flag to `false` to bring the game back. Later
     decisions of this section build the rest of it.
257. **Who did what is a log, not a field on the task** (`chore_log`, `GET /api/activity`).
     Ticking a household task, or checking a recurring one, adds a row with the person and
     the title; taking the tick back removes that person's latest row for the task. Personal
     tasks are not logged. A log row, not `done_by` on the task, keeps the task's wire type and
     its sync untouched and lets a chore done five times show five times. The answer holds the
     latest 50 entries and a count per person and household over 1 to 31 days. Logging
     failures never stop a tick. A person's chores older than the request are not counted.
258. **The household has one pet, and it is computed.** Pebble (the `pebblet` creature) shows on
     the Us tab with a mood from the week's chores and the streak (`features/activity.ts`):
     sleepy with none, content, happy from 2 days in a row or 8 chores, thriving from 5 days
     or 20 chores. Nothing is stored and nothing is won; there is no loot. The streak counts
     days on the device's clock from the server's last 50 entries, and today without a chore
     does not break it.
259. **Today shows the household's open chores, and the shop has a store mode.** With the
     focus on, open household tasks without a due day sit on today's line (personal ones
     stay in All tasks), so a fresh household's list is not an empty day. A shopping list
     has an "At the store" switch: bigger rows, nothing to edit, the screen stays awake and
     ticked items sink into "In the basket".
260. **The evening reminder is planned, not pushed** (`platform/reminders.ts`). It is off until
     the person turns it on in Settings, Appearance, which is when the system asks for
     permission. A local notification cannot look at the data when it fires, so while the app
     is open it plans the next 18:00 with what is true then: dinner not planned first, else
     the open chores, else nothing. It says what was true when the app last looked; a server
     push would be needed to do better. Nothing is scheduled on the web.
