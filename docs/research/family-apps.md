# Cozi, Bring! and OurHome: shared household use

Part of the redesign (epic #142, ticket #144). These apps are references, not
templates. No artwork, names or text from them are copied into Household.

## Method and versions

| App | Platform and version | Source |
|---|---|---|
| Cozi Family Organizer | iOS 2026.11.02 (App Store, 2026-12-10) | Store listing and screenshots, cozi.com help pages |
| Bring! Shopping List & Recipes | iOS 4.115.2 (App Store, 2026-12-10) | Store listing, release notes (4.106 redesign), screenshots |
| OurHome | iOS and Android; no current store listing was found on 2026-12-10, so the app may no longer be maintained | Earlier store listings and vendor material |

**Limit of this analysis:** written by an agent that cannot install apps on a
phone. It relies on store listings, release notes, screenshots and help pages,
not a hands-on session. Tap counts are reconstructed and marked "est.". A walk
through on a phone should confirm them; the decisions do not depend on the
exact numbers.

## Cozi

One hub for a family: a shared calendar, shopping lists, to-do lists, a recipe
box and meal planning. Free with ads; Cozi Gold (about USD 30 a year) removes
ads and adds a month view on mobile, events more than 30 days ahead, change
notifications and a birthday tracker.

| Screen | Layout and actions | Notes |
|---|---|---|
| Today / agenda | Upcoming events per day; each event carries the colour of the member(s) it belongs to | "Who" is shown by a colour dot per family member, set at sign-up |
| Calendar | Day and week list on free; month on Gold; "+" to add | Add sheet has a "who" row of member chips |
| Shopping | Several lists; items with checkbox; add field at the top | Recipe ingredients can be sent to a list |
| To-do | Several lists (chores, packing) | Same component as shopping |
| Meals | Recipe box, schedule a meal on the calendar | Meals are calendar entries |
| Menu | Hamburger or bottom tabs (depending on version) for Calendar, Lists, Meals, Settings | Family members and colours are managed in Settings |

### Flow: add a family event for one member (est. 4 taps plus typing)

1. Open Calendar (1). 2. Tap "+" (2). 3. Type title, pick a time (3).
4. Tap the member chip(s), Save (4).

### Flow: invite a family member (est. 4 taps plus typing)

1. Settings (1). 2. Family members (2). 3. Add member, type name and email (3).
4. Save; the person gets an email to join the shared account (4).

```mermaid
flowchart LR
  S[Settings] --> F[Family members] --> A[Add member] --> E[Email invite] --> J[Member joins shared account]
```

Telling personal from shared: Cozi has one shared family account; "personal"
is only a member colour. There is no private space.

## Bring!

A shared shopping list. Its signature is the **tile view**: items are large
icons in a grid, grouped by section; a tap on a catalogue tile puts it on the
list, a tap on a listed tile removes it (bought). A list view is an option.
Shared lists notify members when something changes. Extras: recipe import into
the list, loyalty cards, store offers. Premium is about USD 9 a year.

| Screen | Layout and actions | Notes |
|---|---|---|
| List | Top: items to buy as tiles; below: recently used and the catalogue by section | Search field with autocomplete; voice entry |
| Item detail | Long press a tile: specification (e.g. "2 l"), photo | Kept short |
| Lists switcher | Header dropdown; each list has members | A list is shared by inviting people to it |
| Recipes | Inspiration feed, import from a website, add ingredients to the list | Fixed import button since 4.106 |
| Profile | Members, notifications, theme | — |

### Flow: add an item (2 taps, or 1 tap plus typing)

1. Tap the search field and type "mil" (1). 2. Tap the "Milk" suggestion (2).
Alternative: tap the tile in the catalogue section (1).

### Flow: buy an item (1 tap)

1. In the shop, tap the tile. It moves to "recently used".

```mermaid
flowchart LR
  C[Catalogue tile] -- tap --> L[On the list] -- tap in the shop --> R[Recently used] -- tap --> L
```

### Flow: share a list (est. 4 taps)

1. Open the list menu (1). 2. Members (2). 3. Invite (3). 4. Pick a channel
(messenger, email, link) and send (4).

## OurHome

Chores and rewards for families with children. Parents create chores, assign
them to members, give each a point value and a repeat; children tick chores
off; parents approve; points buy rewards the parents define. Also a shared
calendar, shopping list and messages.

| Screen | Layout and actions | Notes |
|---|---|---|
| Chores | List per member or per day; tick to complete | Child accounts see only their chores |
| Chore editor | Title, assignee(s), points, repeat, time of day | Rotating assignment |
| Approve | Parent sees completed chores to approve | Points only after approval |
| Rewards | Rewards with a point price; redeem | Defined by the parents |
| Points | Totals per member | Leaderboard feel |

### Flow: assign a chore with points (est. 5 taps plus typing)

1. Chores (1). 2. "+" (2). 3. Type title, tap assignee (3). 4. Set points (4).
5. Save (5).

### Flow: complete, approve and redeem (est. 4 taps across two people)

1. Child ticks the chore (1). 2. Parent opens Approve (2). 3. Parent approves
(3). 4. Child redeems a reward (4).

```mermaid
flowchart LR
  P[Parent creates chore + points] --> K[Child ticks] --> A[Parent approves] --> B[Points balance] --> R[Redeem reward]
```

## Comparison of what matters to us

| Question | Cozi | Bring! | OurHome |
|---|---|---|---|
| How is "whose is it" shown? | Member colour dot | List membership | Assignee avatar |
| Personal versus shared | Only shared (one family account) | Per list | Per child account |
| One hub for many tools | Yes, tabs | No, one job done very well | Partly |
| Invite | Email to the family account | Link or messenger per list | Family code |
| Where is "add" | "+" top or bottom per screen | Search field on top | "+" button |

## Adopt, adapt, reject

| # | Idea | Decision | Reason for Household |
|---|---|---|---|
| 1 | Bring!'s tile view for the shopping list | Adapt | Fast to tap in a shop; we offer tiles as an option next to our aisle-grouped list, because our items carry amounts that tiles hide. |
| 2 | Tap a bought tile to move it to "recent", tap again to re-add | Adopt | Re-buying is the most common shopping action; recently bought items become one-tap suggestions (#155). |
| 3 | Notify members when a shared list changes | Adapt | We already sync live; we show a small "changed by" marker rather than push notifications, which are not in today's app. |
| 4 | Cozi's member colour on calendar items | Adapt | We colour by space, not by person, and show the person as an avatar, because a person may be in several households (#149). |
| 5 | Cozi's one hub with tabs | Adopt | Our app is a hub too; the epic's five-tab bar follows this, with the less used tools behind the avatar menu (#151, #157). |
| 6 | Cozi's single shared family account | Reject | Household has personal and household spaces per person; one shared login would lose personal content and privacy. |
| 7 | OurHome's points for chores | Adapt | We already have quests and rewards; points come from ticking tasks on Today and feed the world (#152, #160), without a parent approval step. |
| 8 | Parent approval of completed chores | Reject (for now) | Needs roles we do not have; household members are equals today. |
| 9 | Invite by link sent through any messenger (Bring!) | Adopt | We already have household invite links; the setup flow should offer the system share sheet first (#158). |
| 10 | Ads in the free tier (Cozi) | Reject | Open source and self-hosted; no ads. |
| 11 | Assignee chip row in the add sheet (Cozi, OurHome) | Adopt | Our tasks have an assignee; showing members as chips in the Add sheet makes it one tap (#153). |
| 12 | Recipe ingredients straight to the list (Cozi, Bring!) | Adopt | Matches our plan to shop flow; missing ingredients land on the list without extra steps (#155). |

## Sources

- Cozi on the App Store (version 2026.11.02, Gold features): https://apps.apple.com/app/id407108860
- Bring! on the App Store (version 4.115.2, release notes): https://apps.apple.com/us/app/-/id580669177
- Cozi shopping lists: https://www.cozi.com/shopping-lists/
- OurHome overview: https://www.trendhunter.com/trends/ourhome
