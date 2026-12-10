# Samsung Food, Mealime and Paprika: plan, shop and cook

Part of the redesign (epic #142, ticket #145). References, not templates. No
artwork, names or text from these apps are copied into Household.

## Method and versions

| App | Platform and version | Source |
|---|---|---|
| Samsung Food (formerly Whisk) | iOS 5.56.0 (App Store, 2026-12-10) | Store listing, release notes, screenshots |
| Mealime | iOS, current App Store version (number not checked) | Store listing and screenshots |
| Paprika Recipe Manager 4 | iOS 4.0.28 (App Store, 2026-12-10) | Store listing, release notes, paprikaapp.com help |

**Limit of this analysis:** the agent that wrote it cannot install phone apps.
It is built from store listings, release notes, screenshots and help pages, not
a hands-on session. Tap counts are reconstructed and marked "est.".

## The three philosophies

- **Mealime is automatic.** You state diet, allergies and dislikes once; it
  proposes a short plan of simple recipes; the shopping list is built for you
  and merged by ingredient; cooking is a step list with timers. Few choices,
  very few taps. Pro adds more recipes and nutrition.
- **Paprika is manual.** You collect recipes (built-in browser and share
  extension import from any site), then plan on a calendar, then push a
  week's ingredients to an aisle-sorted grocery list, with a pantry that can
  be subtracted. Cook mode keeps the screen on and scales servings. One-time
  purchase model, Premium for sync of extras.
- **Samsung Food is social and AI-assisted.** Save recipes from any site into
  collections, plan a week, generate a shared shopping list (and order from
  retailers), Smart Cook Mode step guide, AI-tailored weekly plans (two free
  full-week plans, then Food+, about USD 60 a year).

## Screens

| App | Screen | Layout and actions |
|---|---|---|
| Mealime | Plan | Cards for the 2 to 6 chosen meals; "Build plan" opens a recipe picker filtered by the diet profile |
| Mealime | Grocery list | Generated, grouped by aisle, merged amounts; tick to buy |
| Mealime | Cook | One recipe; steps with a timer per step; large text |
| Paprika | Recipes | Grid or list with categories in a sidebar; search on top |
| Paprika | Browser | In-app browser with "Save recipe" that parses the page |
| Paprika | Recipe detail | Photo, ingredients (tap to cross off), directions, scale, notes |
| Paprika | Meals | Calendar (day, week, month); add a recipe or a note per day |
| Paprika | Groceries | Aisle groups; add from a recipe or a menu |
| Paprika | Pantry | Items with expiry; "in pantry" hint on recipe ingredients |
| Samsung Food | Home feed | Recommendations and creators |
| Samsung Food | Saved | Collections of recipes; import by URL or share |
| Samsung Food | Planner | Week with meal slots; drag recipes in |
| Samsung Food | Shopping list | Shared, grouped, recipe chips show where an item came from |
| Samsung Food | Cook mode | Full screen, one step at a time, ingredients for the step |

Empty states: Mealime opens on its diet questions instead of an empty plan;
Paprika shows an empty grid with a hint to use the browser; Samsung Food fills
the feed with recommendations.

## Main flows

### A. Mealime: empty week to shopping list (est. 5 taps)

1. Open Plan, tap "Build plan" (1). 2. Tap three suggested recipes (4).
3. Tap "Done"; the list is generated (5).

```mermaid
flowchart LR
  P[Plan empty] --> B[Build plan] --> R[Pick recipes] --> G[Grocery list generated] --> C[Cook]
```

### B. Paprika: import a recipe from a website (est. 3 taps)

1. In the browser or Safari, tap Share (1). 2. Tap "Paprika" (2). 3. Check the
parsed recipe, tap Save (3).

### C. Paprika: week plan to grocery list (est. 4 taps per recipe plus 2)

1. Meals, tap a day (1). 2. Add recipe, pick it (3). Repeat per day. 3. Tap the
menu, "Add week to groceries" (5). 4. Untick what is in the pantry, Add (6).

```mermaid
flowchart LR
  I[Import recipes] --> M[Meal calendar] --> W[Add week to groceries] --> Y{Pantry has it?}
  Y -- no --> L[Grocery list by aisle]
  Y -- yes --> S[Skipped]
  L --> K[Cook mode]
```

### D. Samsung Food: AI week plan to list (est. 4 taps)

1. Planner, "Plan my week" (1). 2. Accept or swap meals (2). 3. "Add to
shopping list" (3). 4. Confirm (4).

### E. Cooking mode (est. 2 taps to start, 1 per step)

1. Open the recipe (1). 2. Tap "Cook" (2). 3. Tap Next per step; timers start
from the step.

## Dietary filters

Mealime asks for diet type, allergies and dislikes at onboarding and never
shows a recipe that breaks them. Samsung Food has diet preferences and filters
in search. Paprika has categories and free-text search only.

## Adopt, adapt, reject

| # | Idea | Decision | Reason for Household |
|---|---|---|---|
| 1 | Flow is plan, shop, cook (all three) | Adopt | Our Kitchen is a four-way switch; the epic asks for exactly this sequence (#155). |
| 2 | Auto-generated, merged shopping list from the plan (Mealime) | Adopt | We already have auto plan and pantry; missing ingredients must reach the list without extra steps (#155). |
| 3 | Pantry subtraction before adding (Paprika) | Adopt | We have a pantry; subtracting it avoids buying what is at home. |
| 4 | Diet profile that filters suggestions (Mealime) | Adapt | We have diet tags on recipes; auto plan uses them as filters rather than asking a quiz at first start. |
| 5 | Import from any website via the share sheet (Paprika, Samsung Food) | Adopt | We have recipe import and shared links; a shared link should land in the Add sheet (#153, #154). |
| 6 | Full-screen cook mode with the screen kept on (all) | Adopt | We have cooking mode with keep-awake; it gets big buttons at the bottom for wet hands (#155). |
| 7 | Timer per step (Mealime) | Adapt | Our steps are free text; we offer a timer only when a step mentions minutes, which our cooking feature already parses where possible. |
| 8 | Ingredient chips that show which recipe an item came from (Samsung Food) | Adopt | Helps households see why an item is on the list. |
| 9 | Social feed and creators (Samsung Food) | Reject | New feature, not in today's app; a self-hosted app has no shared feed. |
| 10 | Retailer ordering (Samsung Food) | Reject | Needs commercial integrations; out of scope. |
| 11 | Calendar month view for meals (Paprika) | Reject | The epic keeps to a week; a month view is out of scope for Today (#152). |
| 12 | Week planner with meal slots (Samsung Food) | Adopt | Our planner already has days and slots; it becomes the Plan screen reached from the Kitchen start (#155). |

## Sources

- Samsung Food on the App Store (5.56.0): https://apps.apple.com/us/app/-/id1133637674
- Paprika on the App Store (4.0.28): https://apps.apple.com/us/app/-/id1303222868
- Mealime on the App Store: https://apps.apple.com/US/app/id1079999103
