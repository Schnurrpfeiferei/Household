# Household redesign: information architecture and flows

Epic #142, ticket #149. Built on the research in `docs/research/` (#143 to
#148). Colours, fonts and components are in
[design/DESIGN-SYSTEM.md](design/DESIGN-SYSTEM.md) (#150). Status: **draft,
waiting for the owner's approval of the wireframes**; the build tickets follow
it.

## Design principles

| # | Principle | Where it comes from |
|---|---|---|
| P1 | **One screen, one purpose.** A screen holds one main list or one overview. | Our own (screen audit, #148) |
| P2 | **Overview first, details on tap.** Summaries show at most three rows; the rest is a tap away. | YNAB's plan banner, Splitwise's balance lines (#146) |
| P3 | **Create and edit in a bottom sheet or a screen of its own,** never inline in a list. | Tiimo's add sheet (#143); our audit |
| P4 | **The primary action is at the bottom,** in the lower half of a 6-inch screen. | Tiimo, Splitwise (#143, #146) |
| P5 | **At most five tabs.** Less used tools sit in the avatar menu. | Cozi's hub (#144); platform guidelines |
| P6 | **Progressive disclosure.** Optional fields are hidden behind "More"; defaults are filled in. | Mealime (#145), Splitwise's split sentence (#146) |
| P7 | **One day, one line.** Everything with a time today is on one timeline. | Tiimo (#143) |
| P8 | **The world is a reward, never a gate.** Every feature works without opening it. | Finch, Pocket Camp (#147) |
| P9 | **The space is always visible.** Every header shows the current space's colour chip. | Our own; Cozi's member colours (#144) |
| P10 | **Instant tick, undo instead of confirm.** | Tiimo, Bring! (#143, #144) |

## The user's jobs

| Job | Where it is answered |
|---|---|
| What is next today? | Today: the timeline, next item highlighted |
| What is for dinner? | Today (meal row) and Kitchen (this week's meals) |
| What do I buy? | Kitchen > Shopping, and the count on the Kitchen start |
| What do I owe, and who owes me? | Money overview (balance card) > Who owes whom |
| Which bills are due? | Today (bill rows) and Money overview (bills card) |
| Where did I put it / what is their number? | Library (search across notes, contacts, inventory, wishlists, documents) |
| How is my avatar and what did I win? | World |

## Navigation

```
┌──────────────────────────────────────────┐
│ (avatar ● space chip)   Title            │  ← header: avatar menu top left
│                                          │
│              screen content              │
│                                          │
│   [ screen's own bottom actions ]        │  ← e.g. Plan · Shop · Cook
│ ┌──────────────────────────────────────┐ │
│ │ Today  Kitchen  ( + )  Money  Home   │ │  ← tab bar, Add in the centre
│ └──────────────────────────────────────┘ │
└──────────────────────────────────────────┘
```

- **Tabs:** Today, Kitchen, **Add** (centre, opens the Add sheet), Money, Home (Tasks, Calendar, Routines, Library; #181).
- **Avatar menu** (the round avatar top left): the space switch with each
  space's colour chip, Library, Calendar, Routines, All tasks, Avatar,
  Settings. It opens as a bottom sheet, so its items are in thumb reach.
  Only a tab's first screen shows the avatar; a sub-screen shows back and its
  title, and its space chip still opens the menu (#199).
- Each tab keeps its own stack of sub-screens and its scroll position;
  switching tabs never resets another tab. Back (Android button, iOS edge
  swipe, the header arrow) pops the current tab's stack, never jumps home.

## Every current feature and its new place

Nothing is dropped. "Taps" counts from app start on Today.

| Feature today | Old place | New place | Taps |
|---|---|---|---|
| Tasks due today, tick | Today | Today timeline rows | 1 |
| All tasks of a space, add | Home > Tasks | Avatar menu > All tasks; add with the Add sheet | 2 |
| Chores (repeating tasks) | Home > Tasks, Quick add | All tasks; Add sheet "Chore" | 2 |
| Routines, tick steps | Today, Home > Routines | Today rows (due routines); Avatar menu > Routines | 1 / 2 |
| Calendar entries | Today, Home > Calendar | Today rows; Avatar menu > Calendar | 1 / 2 |
| Notes | Home > Notes | Avatar menu > Library > Notes | 3 |
| Contacts (call, write) | Home > Contacts | Library > Contacts | 3 |
| Inventory | Home > Inventory | Library > Inventory | 3 |
| Wishlists | Home > Wishlists | Library > Wishlists | 3 |
| Documents and folders | Home > Documents | Library > Documents | 3 |
| Search across notes and the rest | (per screen) | Library search | 2 |
| Recipes list, sort, search, tags | Kitchen > Recipes | Kitchen > Recipes card | 2 |
| Recipe detail, scale servings | Kitchen > Recipes (inline) | Recipe screen | 3 |
| Recipe editor, sections | inline | Editor screen (from Recipe or Add) | 3 |
| Recipe import (link, text, photo, file, video) | inline | Import sheet (Kitchen > Recipes > Import, or Add > Recipe) | 2 to 3 |
| Recipe export | Kitchen > Recipes | Recipes library header menu | 3 |
| Recipe completion by AI | Recipe detail | Recipe editor | 3+ |
| Cooking mode | Recipe detail | Today meal row "Cook", Kitchen "Cook", Recipe "Cook" | 2 |
| Meal plans, meals, leftovers | Kitchen > Plan | Kitchen > Plan card | 2 |
| Auto plan | Kitchen > Plan dialog | Plan screen bottom action | 3 |
| Plan to shopping | Kitchen > Plan dialog | Plan screen, "Shopping list" beside the week (#196) | 3 |
| Shopping lists, items, aisles, markets | Kitchen > Shopping | Kitchen > Shopping card | 2 |
| Pantry staples | Kitchen > Pantry | Kitchen > Pantry card | 2 |
| Expenses of a month, filter, search, edit | Money (one scroll) | Money > Month card > Expenses | 2 |
| Categories (add, rename, delete) | Money (one scroll) | Money > Categories | 2 |
| Budgets | Money (one scroll) | Money > Budgets | 2 |
| Who owes whom (households) | Money (one scroll) | Money > Who owes whom | 2 |
| Currency | Money (one scroll) | Money > Categories header ("Currency") | 3 |
| Bills, pay | Money > Bills | Money > Bills card; due bills on Today | 2 |
| Receipts, photo read, convert | Money > Receipts | Money > Receipts; "Scan" bottom action | 2 |
| Savings goals, deposit | Money > Savings | Money > Savings card | 2 |
| Quick add (all kinds, documents) | Today button, Alt+N | Add tab (centre), every tab | 1 |
| Quests, chests, boosts, creatures | Today cards, Home > Quests | World | 1 |
| Creature detail, use a boost | Home > Quests | World > creature | 2 |
| Avatar and wardrobe | Today card, Home > Avatar | World > Avatar; avatar menu > Avatar | 2 |
| Profile, region, picture, password, sign out | Settings > Profile | Avatar menu > Settings > Profile | 3 |
| Households, invite, join, members | Settings > Households, space menu | Avatar menu > Settings > Households | 3 |
| Appearance | Settings > Appearance | Avatar menu > Settings > Appearance | 3 |
| About | Settings > About | Avatar menu > Settings > About | 3 |
| Space switch | header icon (some screens) | Avatar menu, chip on every header | 2 |
| Offline notice | each screen | each screen (unchanged) | 0 |
| Shared link from another app | Kitchen > Recipes import | Add sheet, Recipe link filled in | 0 |
| Household invite link | Join offer | Join offer (unchanged), also in onboarding | 0 |

## The five most common actions

From any tab. "Typing" is not counted.

| Action | Taps | How |
|---|---|---|
| Add a task | 2 | Add, type, tap **Task** (the shortcut saves the typed text as that kind) |
| Tick a task | 2 | Today tab, tick the row (1 on Today) |
| Add a shopping item | 2 | Add, type, tap **Shopping** |
| Add an expense | 2 | Add, type "12.50 pizza", tap **Expense** (amount read from the text) |
| Open today's recipe | 2 | Today tab, tap **Cook** on the meal row |

## Flows

### Start to first task (6 taps)

1. Welcome: pick the language, Continue (1).
2. Your name, Continue (2).
3. Make your avatar and pick a first creature, Continue (3).
4. Household: Skip, or create one (4).
5. Land on Today, which shows one suggestion; tap Add (5).
6. Type, tap Task (6).

```mermaid
flowchart LR
  L[Language] --> N[Name] --> A[Avatar + creature] --> H{Household?}
  H -- skip --> T[Today]
  H -- create / join --> T
  T -- Add --> S[Add sheet] -- Task --> T
```

### Plan a week, shop, cook (4 taps to a shopping list)

1. Kitchen tab (1). 2. Plan (bottom action) (2). 3. Auto plan, Fill week (3).
4. "To shopping list" (4). Missing ingredients minus the pantry are added.
5. In the shop: Kitchen, Shop, tick items. 6. On the day: Today, Cook.

```mermaid
flowchart LR
  K[Kitchen] -- Plan --> P[Plan] -- Auto plan --> P2[Week filled] -- To shopping --> S[Shopping list]
  S -- tick items --> S
  T[Today meal row] -- Cook --> C[Cooking mode]
```

### Scan a receipt to an expense (4 taps)

1. Money tab (1). 2. Scan (2). 3. Take the photo (3). 4. Check, Save as
expense (4).

```mermaid
flowchart LR
  M[Money] -- Scan --> R[Camera] --> D[Receipt read] -- Save as expense --> E[Expense in the month]
```

### Invite a household member (4 taps)

1. Avatar menu (1). 2. Settings (2). 3. Households, the household (3).
4. Share invite link (4); the system share sheet sends it.

```mermaid
flowchart LR
  A[Avatar menu] --> S[Settings] --> H[Household] -- Share link --> X[Share sheet] --> J[Member opens link] --> O[Join offer] --> T[Today in the household]
```

### Complete a task to a reward in the world (1 tap, then 1 to see it)

1. Tick the task on Today (1): toast with Undo; the quest moves.
2. When a quest completes, a chest is earned; the World tab shows a dot.
3. World (1): the chest stands in the village; tap to open.

```mermaid
flowchart LR
  T[Tick on Today] --> Q[Quest progress] --> C[Chest earned] --> W[World tab dot] --> V[Chest in the village] --> O[Open: reward]
```

## Personal and household spaces

- Each space has a colour: personal is ink, households get a colour from a
  fixed palette by id (design system). The current space shows as a **chip**
  (colour dot and name) next to the avatar in every header.
- The avatar menu lists spaces with their chips and member avatars; one tap
  switches.
- On Today, which mixes spaces, each row from a household shows a small chip;
  personal rows show none.
- The Add sheet shows "Goes to: ● Space" and lets you change it in the sheet.
- No filter is needed on Today: rows are few and marked.

## Wireframes (low fidelity, phone)

Each screen has one purpose and at most one main list. `[ ]` is a button,
`( )` the centre Add.

### Today

```
(●Sa · Personal)            Today
 Mo Tu [We] Th Fr Sa Su            ← week strip
 ▾ Morning
   ○ 08:00  Take out bins     ●Flat
   ○        Morning routine  [Start]
 ▾ Afternoon
   ○ 12:30  Lunch: Dal (2)   [Cook]
   ○        Rent due 850 €   [Pay]
 ▾ Evening
   ○ 19:00  Football (event)
 [All tasks]
 Today  Kitchen  ( + )  Money  World
```

### Kitchen

```
(●Sa · Flat)               Kitchen
 ┌ This week ─────────────────────┐
 │ Mo Dal · Tu – · We Pasta  ›    │
 └────────────────────────────────┘
 ┌ Shopping: 7 to buy          ›  ┐
 ┌ Pantry: 2 running low       ›  ┐
 ┌ Recipes: 24                 ›  ┐
 [ Plan ]   [ Shop ]   [ Cook ]
 Today  Kitchen  ( + )  Money  World
```

### Money

```
(●Sa · Flat)                Money
 ┌ December ── spent 412 € ─── › ┐
 ┌ Bills due: Rent in 3 days ─ › ┐
 ┌ Savings: Holiday 60 % ───── › ┐
 Budgets ›   Who owes whom ›   Categories ›
 [ + Expense ] [ Scan ] [ + Bill ]
 Today  Kitchen  ( + )  Money  World
```

### Add sheet

```
 ───── (grab handle) ─────
 Add to  ●Flat ▾
 [ milk 2                       ] 🎤
 [ Task ] [ Shopping ] [ Expense ]
 [ Note ] [ Recipe ]   [ Scan receipt ]
 More kinds ›
```

The typed text is saved by tapping a kind; with an empty field a kind opens
its full form. The guessed kind is drawn solid.

### Recipe

```
 ‹ Recipes                 ⋯
 [ photo / hero ]
 Dal · 40 min · Serves [- 2 +]
 Ingredients
   200 g lentils …
 Steps
   1. …
 [ Plan ]           [ Cook ]
```

### World

```
(●Sa)                       World
 ⭐ 120   Lv 4   🎒
      3D village, avatar, creatures
 ◯ joystick                 [ Act ]
 Today  Kitchen  ( + )  Money  World
```

### Avatar menu (bottom sheet)

```
 ───── (grab handle) ─────
 ● Personal            ✓
 ● Sunny Flat   (Sa)(Jo)
 + New household
 ─────────────────────────
 Library   Calendar   Routines
 All tasks  Avatar    Settings
```

## Departures from today

Recorded in [DECISIONS.md](DECISIONS.md) under "Redesign (#142)".

## As built (#161)

| Part | Code | Notes |
| --- | --- | --- |
| Tabs, stacks, avatar menu, header with space chip | `src/nav.ts`, `src/shell/`, `src/Home.tsx` | Decisions 191 and 192 |
| Today timeline | `screens/Today.tsx`, `features/timeline.ts` | Day parts are kept on the device (decision 194) |
| Add sheet | `screens/AddSheet.tsx`, `features/addGuess.ts` | Decision 196 |
| Kitchen | `screens/Kitchen.tsx`, `Planner.tsx`, `Shopping.tsx`, `Pantry.tsx` | Decisions 197 to 199 |
| Recipes | `screens/Recipes.tsx`, `screens/recipes/` | Library, detail, editor, import sheet (decision 200) |
| Money | `screens/Money.tsx`, `screens/money/`, `Bills.tsx`, `Receipts.tsx`, `Savings.tsx` | Decision 201 |
| Library | `screens/Library.tsx` | Documents keep their own search (decision 202) |
| First start | `Onboarding.tsx`, `features/onboarding.ts` | Four screens; no creature choice yet (decision 203) |
| World | `src/world/` | Web draws the village live, phones a still version (decisions 204 and 205) |

Differences from the wireframes above: the chest opening screen still uses 2D
pictures, and the contacts, inventory and wishlist editors are still dialogs, not
sheets.
