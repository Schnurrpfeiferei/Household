# Finch and Animal Crossing: companion and world design

Part of the redesign (epic #142, ticket #147). Feeds the world spike (#159).
References, not templates: no artwork, characters, names, music or text from
these games are copied into Household, and the world we build must be our own
(our avatar, our creatures, our art style).

## Method and versions

| App | Platform and version | Source |
|---|---|---|
| Finch: Self-Care Pet | iOS 3.73.233 (App Store, November 2026) | Store listing, screenshots, release notes |
| Animal Crossing: Pocket Camp Complete | iOS and Android, one-time purchase, released 2024-12-02 | Nintendo's announcement and product pages, store listing |
| Animal Crossing: New Horizons | Nintendo Switch | Used only for world layout and day/night ideas |

**Limit of this analysis:** the agent that wrote it cannot install apps or play
games. It is built from store listings, vendor pages, screenshots and
well-documented public descriptions, not a hands-on session. Tap counts are
reconstructed and marked "est.".

## Finch

A self-care app where your small bird pet grows as you do short exercises and
reach your own goals. Free with Finch Plus (subscription) for extra content.

| Screen | Layout and actions | Notes |
|---|---|---|
| Home (the pet) | The pet in its room fills the top half; today's goals as a list below; a button to start a check-in | The world is always one glance away but goals are the main list |
| Morning check-in | Mood pick, short reflection; the pet then leaves on an "adventure" | One question per screen |
| Goals | Tap to complete; each completion gives energy to the pet with a small animation and sound | Completing is one tap |
| Evening check-in | Gratitude prompt; the pet comes back and tells a short story | Closes the day |
| Shop / wardrobe | Clothes and room items bought with in-app currency earned from goals | Rewards shown where the pet lives |
| Insights | Mood and goal history | Behind a tab, not on the home screen |
| Onboarding | Name the pet, pick its colour, set first goals; about 10 short screens | Paywall offer appears after onboarding, can be closed |

### Flow: first start to a named pet (est. 12 taps plus typing)

1. Welcome (1). 2. A few questions about what you want to work on (5).
3. Hatch the egg, name the pet (7). 4. Pick 2 to 3 starter goals (10).
5. Offer of Plus, close (11). 6. Home (12).

### Flow: real-life action to pet reaction (1 tap)

1. Tick a goal on Home. The pet gains energy at once; the reaction plays on
   the same screen.

```mermaid
flowchart LR
  G[Tick goal] --> E[Energy +] --> A[Pet animation] --> R[Adventure progress] --> S[Story in the evening]
```

Widgets: home-screen widgets show the pet and today's progress.

## Animal Crossing: Pocket Camp Complete

A paid, offline-first version of Pocket Camp: you run a campsite, meet animal
characters, craft furniture, fish and catch bugs, and decorate with thousands
of items. No ongoing in-app purchases; internet only for some features.

| Element | How it works on a phone |
|---|---|
| Controls | Tap the ground to walk there; tap a character or object to interact; no joystick |
| Camera | Fixed, high three-quarter view that follows the player; pinch to zoom in camp |
| Places | Several small areas (camp, beach, river, island) reached from a map, each one screen wide; no open world |
| Placing items | Edit mode on a grid: pick an item from a drawer at the bottom, drag it, rotate with a button |
| Session length | A useful visit can take under a minute: collect from a tree, talk to one character, leave |
| Day and night | Follows the device clock; light and music change |
| Rewards | Requests from characters, materials, tickets from events |

### Flow: give a requested item (est. 3 taps)

1. Tap the character (1). 2. Tap the request bubble (2). 3. Tap Give (3).

### Flow: place a furniture item (est. 4 taps and a drag)

1. Tap Edit camp (1). 2. Open the item drawer, pick the item (3). 3. Drag it,
tap Done (4).

```mermaid
flowchart LR
  C[Camp] --> E[Edit mode] --> D[Item drawer] --> P[Drag to grid cell] --> K[Done]
```

## Animal Crossing: New Horizons (layout ideas only)

An island with a central plaza, a few buildings that each hold one service,
paths and a river; a fixed camera tilted down that follows the player and
turns slightly at the island edge. The island is small enough to cross in
about half a minute. Day and night follow the real clock.

## Adopt, adapt, reject

| # | Idea | Decision | Reason for Household |
|---|---|---|---|
| 1 | Real-life action rewards the companion at once (Finch) | Adopt | Ticking a task on Today must feed the world; the reward should be visible on next open (#160 acceptance). |
| 2 | The pet's home sits above the day's goals (Finch) | Reject | Our Today is the timeline; the world is its own tab and must never be needed to use a feature. |
| 3 | Clothes and room items bought with earned currency (Finch) | Adapt | We have chests, items and an avatar wardrobe; chest rewards can be placed in the village. |
| 4 | Morning and evening check-ins (Finch) | Reject | Mood tracking is not a household feature and would be new. |
| 5 | Tap to walk, no joystick (Pocket Camp) | Adapt | The epic asks for a joystick bottom left; we also offer tap-to-walk for one-handed use (#160). |
| 6 | Fixed, tilted camera that follows the player (both) | Adopt | Easier on a phone than a free third-person camera; the spike should start with it (#159). |
| 7 | Small areas instead of an open world (Pocket Camp) | Adopt | Keeps performance and battery within a mid-range phone's budget; one small island first. |
| 8 | Day and night from the device clock (both) | Adopt | Cheap to do with lighting and makes the village feel alive; switched off by "calm" or reduced motion. |
| 9 | Grid edit mode with an item drawer at the bottom (Pocket Camp) | Adopt | The simplest way to place rewards; bottom drawer matches our thumb-zone rule. |
| 10 | Buildings that each hold one service (New Horizons) | Adapt | Buildings become optional shortcuts to features (Kitchen, Money); every feature stays reachable without the world. |
| 11 | Paywall after onboarding (Finch) | Reject | No paid plans. |
| 12 | Events with limited-time items (Pocket Camp) | Reject | Creates pressure to open the app daily; we want calm, short sessions. |
| 13 | Very short sessions are complete (Pocket Camp) | Adopt | The world should reward a 30-second visit; no long tasks inside it. |
| 14 | Widgets with the companion (Finch) | Reject (for now) | Native work per platform, not in today's app. |

## Sources

- Finch on the App Store (3.73.233): https://apps.apple.com/pk/app/id1528595748
- Pocket Camp Complete announcement: https://nintendo.com/us/whatsnew/mobilenews-animal-crossing-pocket-camp-complete-is-now-available
- Pocket Camp Complete product page: https://nintendo.com/us/store/products/animal-crossing-pocket-camp-complete-mobile
