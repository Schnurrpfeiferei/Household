# Screen audit: one-page overload

Part of the redesign (epic #142, ticket #148). Every file in
`apps/mobile/src/screens` plus the shell (`Home.tsx`, `Onboarding.tsx`), what
it holds, and how it should split. Audited on 2026-12-10 at commit `bfde8c7`
plus the research documents; screenshots were taken in a browser at 390 × 844
(a 6-inch phone) against a local server with a fresh account.

Block types: **F** form (inline, not in a dialog), **D** dialog form, **L**
list, **S** summary, **X** details, **C** controls (switches, filters, month
pickers).

## The rule: one screen, one purpose

A screen answers one question or does one job. It may hold **one** main list
or **one** overview; everything else is one tap away:

- **Overview first, details on tap.** Money shows three numbers; the budgets
  list is its own screen.
- **Create and edit in a bottom sheet or a screen of its own,** never inline
  above or below a list. The recipe editor is a screen; adding a task is a
  sheet.
- **Controls belong to their list.** A month picker or a category filter sits
  in the header of the list it filters, not as a separate block.
- **The primary action is at the bottom.** One add button per screen, in the
  thumb zone.

Examples: "Shopping list" holds the list of items; the list switcher is a
header menu; adding an item is a sheet. "Recipe" shows one recipe; "Cook" and
"Plan" are buttons at the bottom. "Money" shows the month balance, bills due
and savings; each opens its own screen.

## Findings that apply to every screen

1. **Add buttons are missing on most screens.** Screens register an add
   button and a search field with `useDock`, but since #135 the shell draws
   only the tab bar, so Tasks, Notes, Contacts, Inventory, Wishlists,
   Documents, Routines, Calendar, Shopping, Planner, Bills, Receipts, Savings
   and Money have no visible way to add anything (Quick add on Today and
   Alt+N on the web are the only way in). Search and kind filters are gone
   too. The new shell (#151) must draw them again.
2. **The Money switch is mislabelled.** `money-view-expenses` says "Bills" and
   `money-view-bills` says "Expenses" in English, so the first option opens
   expenses under the name "Bills" (see `before/money.png`). Fixed with #156.
3. **Hooks after an early return in `Home.tsx`.** `useRef`, `useState` and
   two `useEffect`s run after the `if (hub.onboarding) return` and `if
   (joinToken) return` branches, so the shell crashes with "Rendered fewer
   hooks than expected" when the profile loads and onboarding starts. Seen in
   the browser with a new account. Fixed by the new shell (#151).
4. **The space switcher only appears on some screens** (spaced ones), as a
   small avatar stack in the header; on Today and Settings nothing says which
   space is current.
5. **Settings and the space switch sit at the top** of the screen, out of
   thumb reach on a 6-inch phone.

## Every screen

| File | What it holds | Blocks | Verdict | Split |
|---|---|---|---|---|
| `Home.tsx` (shell) | Header with back, title, space switcher, settings; four-area tab bar; the "Home" menu of ten cards; settings; Quick add | C, L (10 cards), C | Must split | Bottom tab bar with Today, Kitchen, Add, Money, World; avatar menu for spaces, Library and settings (#151, #157) |
| `Onboarding.tsx` | Welcome, handle, name, avatar, region, picture, birthday | F × 7 steps | Fine (one step each) but long | 3 to 5 steps; region, picture and birthday move to the profile (#158) |
| `Today.tsx` | Avatar card, quests card, companion card, routines, tasks due, meals, bills due, shopping lists, calendar today and tomorrow, empty card | S × 3, L × 2, S × 4 | **Too much** | One timeline of the day (tasks, routine steps, meals, bills, events) with a week strip; avatar, quests and companion go to World (#152) |
| `AutoPlan.tsx` | Dialog to fill a week automatically | D | Fine | Stays a sheet, reached from Plan (#155) |
| `AvatarEditor.tsx` | Avatar preview, wardrobe, colours; also exports the Today avatar card | X, C, L | Fine | Own screen, reached from World and the avatar menu |
| `Bills.tsx` | Bills list, add/edit dialog, pay dialog | L, D × 2 | Fine | Own screen in Money (#156) |
| `BoostDialog.tsx` | Using a boost on a creature | D | Fine | — |
| `Calendar.tsx` | Week of entries, add/edit dialog | L, D | Fine | Events also show on Today (#152); calendar stays as its own screen |
| `Contacts.tsx` | Search, contacts list, editor dialog | L, D | Fine | Library kind (#157) |
| `Cooking.tsx` | Full-screen step-by-step cooking with timers | X | Fine | Full screen with big bottom buttons (#155) |
| `CreatureDetail.tsx` | One creature's stats and boosts | X, D | Fine | Opened from World |
| `Documents.tsx` | Folders, documents list, upload, edit dialog, folder dialog | C, L, D × 2 | Fine | Library kind (#157) |
| `Households.tsx` | Households list, members, invite link, create and join forms | L, F × 2, X | **Too much** | Household list; household detail (members, invite) on its own page; create and join in a sheet (#157, #158) |
| `Inventory.tsx` | Search, items, editor dialog | L, D | Fine | Library kind (#157) |
| `Money.tsx` | Switch (expenses, bills, receipts, savings); month picker; month total with categories; budgets list with change and remove; set budget; who owes whom; search; category filter; expenses list with change and remove; categories list with rename and delete; add category; currency; four dialogs | C, C, S, L, L, F, C, L, L, C, D × 4 | **Must split** (the worst) | Overview with three cards (month, bills due, savings); own screens for expenses of a month, budgets, who owes whom, categories, bills, receipts, savings; add expense in a sheet (#156) |
| `Notes.tsx` | Search, notes list, editor dialog | L, D | Fine | Library kind (#157) |
| `Pantry.tsx` | Staples list with inline add field | L, F | Too much (small) | Add field becomes the bottom add button (#155) |
| `Planner.tsx` | Plans switcher, week of days with meals, add meal dialog, plan dialog, auto plan, shopping dialog | C, L, D × 3 | Too much | Plan screen with the week only; auto plan and "to shopping" as bottom actions (#155) |
| `QuickAdd.tsx` | One dialog for task, shopping item, expense, note with a kind switch | D | Fine | Becomes the Add sheet with shortcuts (#153) |
| `Receipts.tsx` | Receipts list, receipt dialog with photo, read, items; convert to expense dialog | L, D × 2 | Fine | Own screen in Money; scan from the Money bottom bar (#156) |
| `Recipes.tsx` (861 lines) | Import buttons, export, sort; recipes list; the open recipe's detail (ingredients, steps, scaling, cook, plan, to shopping list, AI completion); the editor inline (title, times, sections, ingredients, steps, tags, nutrition); the import form (link, text, photo, file) inline; two dialogs | C, L, X, F (editor), F (import), D × 2 | **Must split** | Library (search, filters, one add), Detail (hero, ingredients, steps, Cook and Plan at the bottom), Editor (own screen, steps: basics, ingredients, steps, draft kept), Import sheet; one file per screen (#154) |
| `RegionForm.tsx` | Language, format, currency, week start, units | F | Fine | Profile page |
| `Rewards.tsx` | Quests, chests, boosts, creatures with filter; also the Today cards | L × 4, C | **Too much** | World tab with a bag (chests, boosts) and creatures; quests stay visible in the World HUD (#160) |
| `Routines.tsx` | Routines list with steps to tick, editor dialog | L, D | Fine | Routine steps also on Today (#152) |
| `Savings.tsx` | Goals list, goal dialog, deposit dialog | L, D × 2 | Fine | Own screen in Money (#156) |
| `Settings.tsx` | Menu of four pages; profile (name, handle, picture, region, password, sign out); households; appearance; about | L, F × 3 | Too much (profile page) | Settings list in the avatar menu; profile split into profile and password (#157) |
| `Shopping.tsx` | Lists switcher, add list, market picker, filter, aisle-grouped items, three dialogs | C, L, D × 3 | Too much | Shopping screen with one list; the list switcher as a header menu; add at the bottom (#155) |
| `Tasks.tsx` | Tasks of the space, add dialog | L, D | Fine | Tasks live on Today; this list stays as "All tasks" reached from Today (#152) |
| `Wishlist.tsx` | People sections with wishes, person and wish dialogs, search | L, D × 2 | Fine | Library kind (#157) |

Counts: 27 files (25 screens and 2 shell files). Fine: 17. Too much: 7
(Today, Households, Pantry, Planner, Rewards, Settings, Shopping). Must split: 3
(Home shell, Money, Recipes).

## Before screenshots

Taken on 2026-12-10, 390 px wide, a new account with one household and no
content, so lists are empty; the real screens are longer.

| Screen | Why it is here |
|---|---|
| ![Money](before/money.png) | Money: a switch with the wrong labels, month buttons, total, budgets, search, filter, list and categories in one scroll (cut at 2,200 px); no add button. |
| ![Kitchen recipes](before/kitchen-recipes.png) | Kitchen: a four-way switch, three import and export buttons and a sort before the first recipe; no add button. |
| ![Today](before/today.png) | Today: three reward cards push the day's items below the fold. |
| ![Home](before/home.png) | Home: ten menu cards in one long list; every tool is two taps deep and none is visible. |
| ![Settings](before/settings.png) | Settings: reached by an icon at the top right; the space switch is a second icon beside it. |
