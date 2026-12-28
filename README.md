# Household

An open-source, self-hostable app to run a household: recipes, cooking, money,
home and life. The apps are one React Native app (Expo, TypeScript) for iOS and
Android; the server is Rust (axum, Postgres) and shares no code with the app
except the REST API.

**Household focus:** the app is built for the people of one home (Today, Kitchen and Us). The creature game, the world and the Hub's online play are switched off with `HOUSEHOLD_FOCUS` in `apps/mobile/src/nav.ts` (decision 256); the code is still there. Us shows the household's pet, a bar per person for the week's chores and what was done last; shopping has a store mode; an optional evening reminder is under Settings, Appearance (decisions 257 to 260).

**Early days:** people can form [households](#households) and keep a shared
to-do list, [contact list](#contacts), [home inventory](#home-inventory), [notes](#notes) and [calendar](#shared-calendar) that work [offline](#to-do-tasks),
in the [mobile app](#mobile-app-react-native). It has sign-in, a light or dark
appearance, and English, German, Spanish, French and Italian
([translations](docs/TRANSLATIONS.md)). The server has an
[admin dashboard](#admin-dashboard) for its admin. The server is a
[Laravel for Rust](https://laravel.com/rust) application with a REST API only;
the app asks it for what changed instead of holding a connection open. The
server still contains the template's chat, which no app shows.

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
offline like contacts. An empty place or note stays empty. The server database tests for it
(`apps/server/tests/behaviour.rs`) need `TEST_DATABASE_URL`. See decision 115.

## Wishlists

Home also keeps wishlists: gift ideas per person, or without one. A person has a
name; a wish has a title, an optional note, an optional link (`http` or `https`
only; other schemes are refused) and a "got" box. Wishes without a person come
first, then a section per person by name, open wishes before got ones. A wish
can be moved to another person of the same space, and deleting a person deletes
their wishes after saying how many. Search takes several words and looks in the
title, note and link. People and wishes belong to the current space and work
offline: a wish for a person made offline waits until the server has the person.
See decision 117.

## Recipes

The Kitchen area holds the current space's recipes. A recipe has a title, a
description, servings, preparation and cooking minutes, ingredients (name,
amount, unit, note), steps, tags, optional nutrition per serving and a source.
Units come from one fixed list (mass, volume, spoons, counts) and tags from
another in six groups (cuisine, dish, diet, nutrition, time, meal; at most one
meal tag), both translated; the server rejects what is not listed. An amount is
`2`, `1.5` or `1/2`; other text is refused and an unknown amount stays empty.
Ingredients and steps can be split into named sections that are added, renamed,
moved and removed without losing rows (removing a section moves its rows to the
section before it); a recipe without sections is a plain list, and step numbers
continue across sections. The list searches titles and ingredients, has meal
tabs (in the bottom bar) with counts, tag filters and three sorts (newest, A to
Z, quickest). Recipes work offline like items. See decision 119.

On a recipe's page the servings can be changed with the minus and plus buttons:
every amount follows (4 to 6 servings multiplies by 1.5, an empty amount stays
empty), and the saved recipe does not change. The profile has a setting for
metric or imperial units (`unit_system`; without it, imperial for US locales and
metric elsewhere). Mass (g, kg, oz, lb) and volume (ml, l, fl oz, cup) convert
within themselves; spoons and counts stay; a cup is never turned into grams.
The unit chooser of the editor offers the units of the chosen system and keeps a
saved foreign unit visible. See decision 120.

Recipes can be exported (all, or one from its page) as a JSON backup, Markdown
or schema.org Recipe, and imported from a JSON backup or a schema.org Recipe
file. Import skips recipes that already exist (same title and ingredients),
counts unusable ones and reports both; a broken file imports nothing. Units
and tags are matched in all five languages; an unknown unit goes into the
ingredient's note. See decision 121.

A recipe can also be imported from a web link (Recipes, "Import from a web link").
The server loads the page in a background job that survives a restart, uses the
page's schema.org recipe data when it is complete (no AI, no key), and otherwise
asks the AI the admin chose. The result opens in the editor, with ingredients
that have no amount marked and AI-estimated nutrition labelled, and nothing is
saved until you press Save. Links to local and private networks are refused,
also through redirects. See decisions 143 to 148.

A recipe can also be imported from pasted text (up to 20 000 characters) or from a
photo (JPEG, PNG, WebP or GIF up to 10 MB; camera or file, and on the web also drag
and drop or paste) in the same dialog (#27). The AI the admin set up for parsing reads
the text, the one set up for reading photos reads the picture. An amount the source
does not give stays empty and is marked, a description about the source is dropped,
and sections exist only when the source has parts. Over-limit input is refused before
a job starts, and a model that cannot read images gives a clear message. See decisions
149 to 151.

A link to a short YouTube, Instagram or TikTok video (up to 5 minutes) can be imported
too (#28). The server downloads the caption and the video with yt-dlp, reads the sound
with the admin's transcription AI and a few frames with the vision AI (each only if set
up; the caption alone also works with the text AI), and deletes every temporary file
when the job ends. The recipe keeps the video link as its source. A private, removed or
unsupported link gives a message. On Android and iOS, sharing a link from another app
opens the import with it filled in (needs a native build, see decisions 152 to 155); on
the web the link is pasted. yt-dlp and ffmpeg are in the server image at pinned versions;
`IMPORT_YT_DLP`, `IMPORT_FFMPEG` and `IMPORT_WORK_DIR` name other programs or a work
folder. To update yt-dlp, change the two `ARG`s in `apps/server/Dockerfile` (version and
SHA-256 from the release's `SHA2-256SUMS`).

In the recipe editor, "Add the missing part with AI" (#29) takes a message of up to 1000
characters, such as "how to make the dough", and asks the admin's parsing AI for only the
missing ingredients and steps. They are shown marked as written by AI; "Save with these
rows" saves the recipe with them, "Discard" leaves it as it was. Existing rows, their
order and the servings never change, and a row already in its section is dropped. Without
an AI set up the app says so. See decisions 156 and 157.

Cooking mode (the Cook button on a recipe) shows one step at a time in large
text with the section, progress and previous and next buttons; the ingredients
are shown on demand. Times in a step ("30 minutes", "1 hour 30 minutes", in all
five languages) offer a timer; several can run. The screen is kept on while it
is open, and the person is told where the device does not allow it. See
decision 122.

Voice control is an opt-in switch in cooking mode (remembered on the device). It
understands "next", "back", "repeat", "start timer" and "stop timer" in the five
languages, only as a whole short phrase ("pass me the next bowl" does nothing).
Recognition is the platform's own (Android, iOS, and the browser's on web); the
microphone is asked for only when it is switched on, and a refusal or a missing
recogniser is said on screen while the buttons keep working. Audio never goes to
this server; the device's recogniser may send it to its maker. See decision 123.

Shopping lists are in the Kitchen area (Shopping). A space has several lists,
usable offline. An item has an optional amount and unit; ticking puts it in the
basket and "Clear" removes the ticked ones. Adding 200 g flour to a line of 100 g
flour makes one line of 300 g: lines merge only when the name (ignoring case and
spaces) and the unit match, the line is not ticked, and both or neither have an
amount, so cups and grams stay apart. "Add to shopping list" on a recipe adds its
ingredients for the shown servings; the server merges them under a lock so two
people adding at once both count, which needs a connection (offline says so).
Today shows the lists with open items. Whoever made a list or owns its household
may delete it. See decision 124.

The pantry (Kitchen, Pantry) holds the staples a recipe leaves off a shopping
list: one for each person and one for each household, starting with salt, pepper
and oils in the language of the app. A name matches ignoring case and extra
spaces, so "salt" is left off and "sea salt" is not; the list's space decides
which pantry counts, and the answer names what was left off. Lines typed by hand
are never skipped. An emptied pantry stays empty until it is reset. The pantry is
kept on the server, so changing it needs a connection. See decision 125.

A shopping list can be sorted for a supermarket. Each item gets a section (fruit
and vegetables, bakery, meat, and so on) from a word list in the five languages;
an item that matches nothing goes to "Other", shown last, and is never hidden.
The route picker (with search) chooses the order of the sections and is saved on
the device. The standard route is the usual order of a supermarket; the chains'
routes (Aldi, Lidl, Rewe, Edeka, Carrefour, Mercadona, Tesco, Coop) are estimates
made for this app, not data from the chains, and the picker says so. Items can be
selected and moved to a shop, which every member sees, and back to the default
list; chips filter by All, default or a shop. A new item is never merged into a
line that was moved to a shop. See decision 126.

The meal planner (Kitchen, Plan) keeps several named plans per space, usable
offline. A week view (Monday to Sunday, with "This week") has breakfast, midday
and afternoon slots, and a slot holds any number of recipes, each with servings
that can be changed, swapped or removed. A plan only offers the recipes of its
own space; deleting a recipe empties its slots. Each day shows about how many
kcal one person gets, adding one serving of each recipe's calories per serving,
and says so when a recipe has none. A day range (next 2 or 3 days, the shown
week, the whole plan or chosen days) can be put on a shopping list: the range
and the number of meals are shown first, an empty range cannot be added, the
amounts are scaled to each meal's servings and merged (pantry staples left off),
and it needs a connection. Today lists today's meals. See decision 127.
Meal prep: cook a recipe once and plan its leftovers on later slots (same recipe,
never before the cooking meal). The shopping list buys the cooked servings plus
the leftover servings once; ending the prep, or deleting the cooking meal, turns
the leftovers into normal meals. See decision 128.
Fill the plan automatically (Plan, three-step wizard, no AI, all on the device):
optional goals (calories per day, diet, longest time, 1 to 4 weeks, servings,
keep or replace), skipped days and meals, then a preview with unfilled slots and
recipes left out for missing data. The same input gives the same plan. See
decision 129.
Money (Money area, follows the space switcher): expenses typed in with an amount
in whole cents (`12,50`, `12.5` and `1.234,56` are read, the rest refused), a day,
a category and a note, shown per month with the total, the sum per category,
search and a category filter. A space has one currency (euro by default, set
from the Money screen, needs a connection). A new space gets ten built-in
categories in the app's language; add, rename and delete work, and a deleted
category leaves its expenses without one. Works offline. See decision 130.
In a household an expense also has a payer and a split (not shared, equally among
all members, for the others, or by percentages that must add up to 100); the
shares always add up to the amount, and the Money screen lists the payments that
bring every balance to zero. Only members can pay or share. See decision 131.
Budgets: a monthly limit for everything or for one category, applying to every
month, with a meter, the amount spent and left, and a word (on track, nearly used
from 80 %, over budget) so that it reads without colour. Spending comes from
expenses only; deleting a category removes its budget. See decision 132.
Bills (Money, Bills) have an amount, a due day and a repeat (once, weekly, monthly,
quarterly, yearly) and show on Today when due or overdue. "Mark as paid" makes the
expense and moves the due day in one step, asking payer and split in a household
(starting from the last payment); a bill due on 31 January goes to 28 February
and then 31 March, and a bill that does not repeat ends when paid. Paying again
after a retry makes no second expense. Savings goals (Money, Savings) have a
target and an optional day, deposits and withdrawals with a history (never below
nothing), progress and the monthly amount needed, rounded up. See decision 133.
Receipts (Money, Receipts) are typed in: shop, day, total and items (a discount is
a negative amount), each with an optional category, and a photo taken online. "Make
expenses" creates one expense per category (items without one go to a category you
pick, a receipt without items becomes one expense of the total), with the payer and
split in a household; it is refused while the items do not add up to the total, which
the app shows and can fix by taking the item sum. A receipt that has been made into
expenses can no longer change, and doing it twice makes no second expense. See
decision 134.

A photo of a receipt can be read by the AI the admin set up for photos (#35; Money,
Receipts, "Read a photo with AI", needs a connection). The receipt is saved at once and
shown as being read; a background job fills in shop, date, total and items, chooses only
categories of the space (or none) and leaves out what is unclear, impossible or
unreasonable. The result is marked "check" until you save it, and nothing becomes an
expense before that. Without an AI, or when it fails, the receipt is saved as failed with
its photo and is typed in. See decisions 158 to 160.

## Documents

Contracts, warranties and scans are kept on the server's own disk, without a
cloud storage service. A person uploads a file from the file picker (and the
camera on phones), gives it a name, and can rename, move, download and delete
it. There is one level of folders, each with a name and a colour; deleting a
folder deletes its files after saying how many. A personal file is seen only by
its uploader. A household's files are seen by every member and changed by the
uploader and the household's owners. Documents need a connection, and the app
says so when offline.

The server's settings are environment variables: `DOCUMENTS_DIR` (the folder,
default `storage/documents`; the compose file mounts the volume
`household-documents` at `/data/documents`), `DOCUMENTS_MAX_MB` (default 25) and
`DOCUMENTS_TYPES` (comma separated, `image/*` allows a whole group; empty means
PDF, images, plain text and common office files). A too large file or a type
not allowed is refused with a message. The bytes are written under a random
name, so no file name can reach another path, and they are served only as
downloads (`application/octet-stream`, `nosniff`, a sandboxing policy). Deleting
a document removes its file. See decision 118.

**Backups.** The database and the documents folder belong together. Back up both
at the same time, for example `pg_dump` of the database and a copy of the
`household-documents` volume (`docker run --rm -v household-documents:/d -v
"$PWD":/b alpine tar czf /b/documents.tgz -C /d .`), and restore both together.
A file whose record is gone is never read; a record whose file is gone answers
"not found" on download.

## Notes

Home also lists the current space's plain-text notes, newest first. A note has
an optional title and optional text, at least one of them; the first line of
the text stands in for a missing title. People search in titles and text, edit
and delete. Notes follow the space switcher, work without a connection like the
tasks (they share the offline notice) and arrive live on other devices. A
deleted note stays on the server as a row without text so that other devices
hear of it.See decisions 96 to 100.

### Recurring tasks

Home also holds recurring chores, maintenance, plants and pets: a name, a kind
and an interval of 1 to 365 days, filtered by kind, with "To do" and "Later"
lists. Checking one stores the day, not the time; it is due again from midnight
on that day plus the interval, and one never checked is due at once. A check
can be taken back, and a task edited or deleted. Today lists the due ones from
every space, overdue first with the number of days late. The lists move at
midnight and when the app returns to the front, and everything works offline.
See decisions 96 to 98.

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

**Not done:** times of day, repeating
entries, reminders and calendar sync are out of scope.

## Daily quests, chests and creatures

Each person gets three quests a day (Today shows them; Home, "Quests &
creatures" has the rest). Finishing one earns a chest: wooden, silver or golden.
Opening a chest plays an animation (it shakes harder before a rarer creature,
bursts, throws confetti and shows the creature) and adds a creature of one of four
rarities, Common, Rare, Epic or Legendary, to the collection. Chests and the
collection have a screen each. The basic wooden chest gives a Legendary one time
in a hundred; silver two, golden six.

The first time a day the quests are opened, someone from the village hands them
over (#230): one of four characters made from the avatar's own clothes, faces and
colours hops in and tells a short story in a speech bubble, then the quests come in
one by one. The character then stays above the quests (#241); later visits that day
show it with its story already told. The server day picks the character and story;
the device remembers the day, so the entrance plays once. Verified in a browser against the real server.

Quests only ask for what people do anyway (#249 to #252): cook a recipe to the end
of cook mode, tick items into the basket while shopping, check off routines, log
expenses, plan meals, finish tasks, pay bills or save. Nothing asks to create a
task, a note or a recipe. The three daily quests come from what the person did in
the last 14 days; a person with few habits gets "get things done around the
house", which every action counts towards. Each week (Monday to Sunday, UTC) adds two
weekly quests, a harder goal for one habit and "finish all daily quests on 5 days",
each worth a royal chest and 120 experience for the companion, which levels it for
dungeons. They show below the daily quests with the days left. Verified in a browser
against the real server and Postgres. See decisions 216 to 218.

Every creature has an element (Fire, Water or Plant), four stats (health, attack,
defense, speed) and a level up to 30. A duplicate from a chest gives its species
experience, and finishing a daily quest gives experience to the creature you picked
as your companion (the switch is on its detail screen; Today shows the companion
and how far it is to the next level). The collection can be filtered by element.
The server works out the stats and levels; nothing of it is sent by the app. Battles
are not built yet: elements and stats are only the data they will use. See
decisions 161 to 163.

Every person has a 3D avatar (decisions 174 to 178 and `docs/design/AVATAR.md`). They
choose skin and hair colour, a hair style and clothes in an editor, in onboarding and
later under Home, "Avatar" or in the profile. The plain T-shirt, jeans and sneakers in
every colour and every hair style are free; every other piece, and every colour of it,
is unlocked one at a time by a clothing chest, which a daily top-tier quest gives on one
day in three instead of a creature chest. Opening it shows the new piece on the avatar and
offers to put it on. The server owns the catalog, what is unlocked and what is worn, and
checks every value. The avatar shows beside the creatures that are its friends, on Today
and in the profile. On the web the editor shows the live figure; on a phone, pictures
rendered ahead of time.

A third chest, the boost chest, drops one-use items for creatures: food and
experience potions (experience) and stat boosters (a small permanent gain to one
stat, up to +10 per stat of a creature). A daily middle-tier quest gives it on one day
in three. Items are listed under Home, "Quests & creatures", "Items", and used from
there or from a creature's detail screen: the app shows what the server says the use
would do and the person confirms. A creature at the level cap or at the stat cap does
not use up the item, and the app says why. A duplicate creature from a chest turns
into experience and the reveal shows the progress. See decisions 169 to 172.

The server decides everything (`apps/server/src/quests.rs` is the catalog; see
decisions 136 to 139 and 161 to 163). It counts progress itself from the changes it receives (a
routine or task ticked off, a recipe cooked, a shopping item ticked, an expense,
a meal, a bill paid or a deposit), picks the quests, makes the roll and stores the result. The
app can only read and ask for a chest to be opened, and quests need a
connection. Days are UTC days. A holiday set is more entries in the catalog (a
`Season` and quests, chests and creatures that name it), not new code. The
names and pictures live in the app; a creature it does not know shows a plain
name and a face made from its key.

## The Hub (#281 to #287)

The Hub is an app of its own (`apps/hub`, see "Running the Hub app" below): a central
server for leaderboards, async PvP and shared events that Household servers may
connect to. Servers work fully offline unless their admin connects them, and nothing
about a person is sent unless they opt in. The Hub trusts no server: every call is
signed with the server's Ed25519 key, a new server proves its domain by serving a
challenge at `/.well-known/household-hub` and then spends a probation without ranked
play (`HUB_PROBATION_DAYS` at the Hub, 7 by default), and the Hub's admin can ban a
server as a whole on the Hub's dashboard.

A server's admin connects it on the admin panel's Online page (`/admin/online`), or
under `/api/admin/hub` (Hub URL, domain, contact email; `SECRETS_KEY` must be set,
because the signing key is kept as a secret). `HUB_URL` on the server only suggests a
Hub; a server is never its own Hub (decision 242). People opt in under `/api/online`
with a public name and get a friend code; opting out makes the Hub forget them. The
server's online tests start the real Hub app as a process on its own test database and
talk to it over HTTP (`apps/server/tests/support`), so every online feature below is
tested from a server through a real Hub. See decisions 223 to 227 and 242 to 244.

Async PvP (#283): a person who opted in saves a team of up to three creatures
(`PUT /api/online/team`); their server builds the snapshot and the Hub checks it
against the catalog and how fast experience can grow. A duel (`POST /api/online/duels`,
ten a day) fights the saved team of someone near the person's rating on the Hub with
the shared battle engine; both sides see the same events, and Elo ratings move only
between instances out of probation. `GET /api/online/leaderboards/pvp` ranks them,
globally or per instance. See decisions 229 and 230.

People who share their numbers also appear on weekly boards of tasks done, meals cooked
and quests done (marked unverified, because the Hub cannot check them), and their
household plays in a weekly league of ten households per group, five divisions, two up
and two down (`GET /api/online/league`). Each quarter is a season with a reward track of
chests and furniture (`GET /api/online/season`, `POST /api/online/season/tiers/{tier}`).
See decisions 231 to 233.

Friends find each other by friend code (`/api/online/friends`), visit each other's
house and creatures, leave one like a day, send pocket items as gifts and trade
items, unplaced furniture or spare creatures. The Hub holds gifts and trades and
records each claim once, so nothing arrives twice (`/api/online/inbox`,
`/api/online/gifts/{id}/claim`, `/api/online/trades`). See decisions 234 and 235.

The Hub's admin sets global events (a goal of tasks, meals or quests everyone reaches
together) and starts a ghost raid on the Hub's dashboard: a
boss with a shared health pool that each person fights once a day with their saved team
(`/api/online/raid`). People share recipes, find others' by title, save a copy and,
when they cook it, give its author season points (`/api/online/recipes`). See
decisions 236 to 238.

In the app, all of this is under "Online" in the avatar menu: joining with a clear note
on what is shared, the arena, boards (unverified ones marked), the league, the season,
friends with visits, gifts and trades, events, the raid and shared recipes. Checked in
a web build against a server that was its own Hub, before the Hub moved into its own
app. See decision 239.

### Running the Hub app (#298 to #300)

The Hub is an app of its own in `apps/hub`, made with `laravel new hub --rust` like
the server, on a Postgres database of its own (`household_hub`), so it can run on
another machine. Its admin dashboard is at its root: the first account that signs up
is the admin, and sign-up closes after it. The dashboard shows an overview (servers,
players, duels and raid hits over 7, 30 or 90 days), the servers (ban, lift a ban, end
a probation early), the players (search by name, friend code or domain), global events
and ghost raids. To run it next to the server:

```powershell
createdb -O household household_hub   # once
cd apps/hub
copy .env.example .env; cargo run -p hub -- key:generate
npm install; npm run build
cargo run -p hub -- migrate
cargo run -p hub                      # http://localhost:8090
```

Then point a server at it on its Online page with `http://localhost:8090` and set
`HUB_ALLOW_HTTP=true` on both, for local runs only: a real Hub is reached over `https`.

`compose.hub.yaml` runs the Hub alone with its own Postgres. Its tests run with
`cargo test -p hub` and use `TEST_HUB_DATABASE_URL`, or the server's `TEST_DATABASE_URL`
with the database `household_hub`, which must exist (`createdb -O household
household_hub`). Verified: sign-up and sign-in (`tests/account.rs`), signed calls,
domain checks and bans (`tests/calls.rs`), the dashboard (`tests/dashboard.rs`), every
online feature from a server through the Hub (the server's online tests), and the
dashboard pages in a browser.

## Quick add

"Add" on the Today screen, and Alt+N on the web from any screen (Ctrl/Cmd+N belongs
to the browser), opens one dialog that makes a task, chore, calendar entry, note,
recipe (title only), shopping item, meal, expense, receipt (shop and total, items
added later) or document in the space that is open. It is a plain form with the few
fields each kind needs, and uses the same checks and offline queue as the kind's own
screen; a file is sent at once and needs a connection. There is no sentence composer.
See decision 135.

## Status

The Rust desktop, web, Android and iOS apps were replaced by the React Native
app (#76). What was checked, and where:

| Part | State | What was checked here |
| --- | --- | --- |
| Server (Laravel for Rust, Postgres) | **Tested** | `cargo xtask ci` (format, clippy, the whole suite) passed against Postgres 16, including the recipe import, photo and text import and AI settings (#26, #27). The AI provider itself is faked in the tests: no real OpenRouter, LiteLLM or Ollama was called, and a real page was not fetched from the internet (the fetcher was tested against pages served on this machine). |
| Mobile app | **Type-checked, unit-tested, seen in a browser** | See [Mobile app](#mobile-app-react-native). Never run on a device or emulator or against the real server. |
| iOS and Android builds | **Never built** | |
| Screen readers | **Not tried** | |
| Dockerfiles, `compose.yaml` | **Written** | Compose file validates. No image was built, nothing was deployed. |

The end-to-end tests that drove the Rust client against the server were removed
with it, so the server's HTTP behaviour (permissions, version checks) is covered
only by the behaviour suite and the app's tests of its own logic.

## Layout

```text
apps/server             Laravel for Rust application, laid out as `laravel new` makes it:
                        `src/{protocol,routes,http,config,services,repositories}`,
                        `database/migrations` (Postgres schema), and the server's own
                        frontend (Inertia, React, Tailwind) in `resources/`
apps/hub                the Hub, a Laravel for Rust application of its own (`laravel new hub
                        --rust`), on its own database, with its admin dashboard in `resources/`
apps/mobile             React Native (Expo, TypeScript) app for iOS and Android
crates/game             game rules both Rust apps share: battles, the quest and creature
                        catalog, house pieces, world items, recipe fields, and their wire types
crates/hub-protocol     the Hub's wire types and the signing of its calls
xtask/                  `cargo xtask ci`, `rules` and `mobile`
```

## Prerequisites

- Rust via [rustup](https://rustup.rs). `rust-toolchain.toml` selects the
  version; run `rustup toolchain install` once if it is not fetched
  automatically.
- [Bun](https://bun.sh), for the mobile app, and Node.js 24 or newer for the server's own frontend.
- Postgres 16, for the server.
- Windows: Visual Studio C++ build tools and a Windows SDK.
- Android SDK and an emulator, or the Expo Go app, to run the mobile app.

## Quick start

Start Postgres (see [Server](#server)), then the server, which needs
`DATABASE_URL`:

```powershell
$env:DATABASE_URL = "postgres://household:household@localhost:5432/household"; cargo run -p server -- migrate --force; cargo run -p server
```

Start the mobile app in a second terminal:

```powershell
bun install --cwd apps/mobile
```

```powershell
bun run --cwd apps/mobile android
```

The first account to register is the admin.

## Mobile app (React Native, #76)

`apps/mobile` is the frontend. It replaced the desktop, web, Android and
iOS shells. It is TypeScript on Expo and talks to the server over REST; no Rust
runs on the client. Texts are JSON files for i18next in
`apps/mobile/src/i18n/locales`, in all five languages.

```powershell
bun install --cwd apps/mobile
bun run --cwd apps/mobile check
bun run --cwd apps/mobile android
```

`check` runs the type check, the translation check and the tests; `android` needs the
server on port 8080. Set `EXPO_PUBLIC_API_URL` to reach a server elsewhere (the
Android emulator uses `http://10.0.2.2:8080` by default).

The app also runs in a browser (react-native-web). `bun run --cwd apps/mobile web`
starts a development server on port 8081 that talks to the server on port 8080
(the server's `CORS_ORIGINS` must list `http://localhost:8081`).
`bun run --cwd apps/mobile export:web` writes a static build to `apps/mobile/dist`,
which asks the server on its own origin: `compose.yaml` serves it with nginx and
forwards `/api` and `/health`, and `/join` and `/invite` links open the app. On
the web the session token is kept in local storage, not a secure store.

The layout follows the redesign (#142, `docs/DESIGN.md`): four tabs (Today as one
timeline, Kitchen, Money, World with a walkable village) around an Add button, and an
avatar menu for spaces, Library, Calendar, Routines, All tasks, Avatar and Settings.
Recipes and Money each have one screen per job; adding goes through bottom sheets.

Done: sign-in and registration (also through an invite link), a four-screen first
start, the space switcher, tasks and routines, calendar, notes,
contacts and the home inventory (all of which work offline: changes wait in a
queue on the device and are sent when the server is reachable), profile with
picture, language and region, password, appearance, households with invite links,
the server's admin page, and the avatar. Links of the form `household://join#token`
and `household://invite#token` open the matching screen.

Verified: type check, translation check, and unit tests of the offline logic, the
sync, the invite links and the avatar drawing. The screens were also tried in a browser
(through its web build) against a stand-in for the server that
only answers the paths they use: sign-in, onboarding, tasks, routines, calendar,
notes, contacts, the settings menu and profile. Not verified: a device or emulator,
picture upload from a device, the admin page with real data, and deep links. The header
switcher with member avatars (#88) was also seen in a browser against the real server
and Postgres. The redesigned screens (#150 to #160) were clicked through in a browser
at phone size against the real server and Postgres; the world's frame rate on phones is
not measured (no device), see `docs/design/WORLD.md`. Dungeons and battles (#260) were
played in a browser at phone size against the real server and Postgres: the dungeon list,
a dungeon with its floors and team, three won floors and their chests. The 3D battle
arena (#311) was played the same way: the arena with the dungeon's entrance, strikes,
element bursts, braces, a faint and a send-in. The island's Tripo models (trees, rocks,
flowers, glowcaps, the fountain) were seen while walking; the furniture and boost item
models were checked as renders, not in a decorated house or a boost chest on screen.

### 3D avatar

The editor (Home, "Avatar") shows the 3D chibi figure: on the web live, waving, turning
when dragged; on iOS and Android as pictures stacked from `assets/avatar3d/sprites`
(`node apps/mobile/scripts/render-avatar-sprites.mjs` renders them again after an item or
a colour is added; it needs Chromium with WebGL and Playwright). Locked items are shown
dimmed; colours are sorted from light to dark. Verified: the web build against the real
server and Postgres (onboarding, the Today card, the editor with locked items, wearing an
item, opening a clothing chest), and that the Android bundle builds. Not verified: a
device or an emulator, so the phone pictures were only checked as images (stacked in a
test script) and not on a screen, and live 3D on a phone was not tried (decision 178).

Chests open on a screen of their own: on the web the chest is a live 3D model that
plays its opening animation in front of a night sky, and a piece of clothing rises out
of it in 3D (decision 210; `docs/design/3D-ASSETS.md` lists the rewards without a 3D
model). Verified: the web build at phone size against the real server and Postgres,
opening a creature, clothing and boost chest, "Open all" with Next, "Use now", and the
flat stage with WebGL turned off. Not verified on a device.

The World (avatar menu) is a full-screen island of about 140 by 112 metres with nine
regions, five dungeon gates, gathering and fishing (finds go into a pocket on the server,
`/api/world/pocket`), grass, rolling hills and sun shadows. Each person decorates their
own town (#314, `/api/town`): the pencil opens an editor with 37 houses, village pieces,
garden pieces and trees to place, turn, move and remove. The manor on the plaza is your
house (`/api/house`, #315): walk in, walk around and place, turn and move any furniture
freely, and pick wallpaper and floor; household members' houses can be visited. The
world and the house open behind a loading screen until every model is in (#316). See
`docs/design/WORLD.md`. Verified: the web build against the real server and Postgres
(walking, placing and turning a windmill, entering the manor, walking and decorating
inside, the loading screens); phones show a flat plan of the house and a still world.

Creatures are 3D models (#306, `docs/design/3D-ASSETS.md`): on the web the chest opening
and the world's companion show the model, animated where it is rigged; phones and the
collection show pictures rendered from the models. Verified: the web build against the
real server and Postgres (a creature rising out of a chest, the companion idling,
walking and stopping in the world), the
pictures of all 21, and the clips in renders. Not verified on a device.

## Languages

The app starts in the device's language if it is one of English, German,
Spanish, French and Italian, and in English otherwise. The profile page (and
the onboarding) chooses another one, saved to the account. The texts are in
`apps/mobile/src/i18n/locales`; [docs/TRANSLATIONS.md](docs/TRANSLATIONS.md)
explains how to change them and add a language. Check them with:

```powershell
bun run --cwd apps/mobile i18n:check
```

## Secrets the server stores

Some features keep a secret, such as an AI provider's API key. The server encrypts it (AES-256-GCM) in the `server_secrets` table with
`SECRETS_KEY`: 32 random bytes in base64, made with `openssl rand -base64 32`. Set
it in the server's environment (the compose file passes it on) and keep it out of
database backups. Without it the server runs but saves no secret; a wrong key
stops the server at start; changing it makes stored secrets unreadable until the
server obtains them again. The admin can replace or remove the secrets listed in
`ADMIN_SECRET_NAMES` on the admin dashboard, but no client can read one back.
See decisions 140 to 142.

## Admin dashboard

The server's own page at `/admin` (through the compose file, `https://<your server>/admin`)
manages the application. The admin signs in with the normal account password. It
holds: an overview with figures and charts (new and active accounts, new households,
imports, entries by kind, household sizes) for the last 7, 30 or 90 days; the
settings (registration mode, invites, the AI for imports, stored secrets, which are
write-only); a table of all accounts, which can be banned, unbanned or deleted; and a
table of all households with their members, which can be deleted. Households are only
counted, never read. The app no longer has admin settings. See decision 180.

Verified: the server tests (`apps/server/tests/admin.rs`) and the dashboard's type and
lint checks. The dashboard was built, not yet looked at in a browser on a phone-sized
window in this pull request.

## AI for imports (admin only)

By default the server uses no AI and sends nothing to one. The admin chooses a
provider per job (reading recipe text, reading photos, transcribing speech) on the
admin dashboard (Settings, "AI for imports"): no AI, OpenRouter (fills in its
address and a model) or a custom OpenAI compatible server such as LiteLLM or Ollama.
The address, model and API key stay editable; the key is stored encrypted like any
secret setting and never shown again, so `SECRETS_KEY` must be set to save one. Only
reading recipe text (links, pasted text) and reading photos are used so far. `IMPORT_ALLOW_LOOPBACK=true` lets an import load
a page from the server's own machine; it is for tests and development and is off
otherwise. See decisions 143 to 148.

## Tests and checks

```powershell
cargo xtask ci
```

That is the dependency rules, `cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test --workspace`. The mobile app has its own:

```powershell
cargo xtask mobile
```

(type check, translation check and unit tests; run
`bun install --cwd apps/mobile` once).

- `apps/server/tests/behaviour.rs`: what the services and repositories do, on
  Postgres, through the application. Each test runs in a transaction that is
  never committed, so the locking that keeps concurrent registrations and
  invites exact is not exercised there: the tests check the outcome only.
- `apps/mobile/src`: the offline engine against a fake server, the validators
  and screens' logic, invite links, region defaults and the avatar drawing.

The server tests need Postgres, and a role that may create databases, because
every test gets a copy of the database:

```powershell
$env:TEST_DATABASE_URL = "postgres://household:household@localhost:5432/household"; cargo test -p server
```

## Known limitations

- No password reset by email, account deletion or channel
  management. Files are only uploaded as documents and the profile picture.
  Deleting an account or a household does not remove the files of its documents
  from disk. Sessions last 30 days.
- The mobile app was never run on a device or emulator.
- A household has one owner, who cannot hand it on, and cannot be renamed.
- Another app on a phone could also claim `household://` links.
- Profile pictures are stored as uploaded, metadata included, and cut to a
  circle from their middle.
- One server instance only.
- Five languages, none right to left.
