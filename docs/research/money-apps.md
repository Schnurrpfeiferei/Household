# Splitwise and YNAB: shared and personal money

Part of the redesign (epic #142, ticket #146). References, not templates. No
artwork, names or text from these apps are copied into Household.

## Method and versions

| App | Platform and version | Source |
|---|---|---|
| Splitwise | iOS, current App Store version (number not checked) | Store listing, screenshots, Splitwise help |
| YNAB (You Need A Budget) | iOS and Android | Store listing, YNAB support articles (moving money, split transactions, getting started) |

**Limit of this analysis:** the agent that wrote it cannot install phone apps.
It relies on store listings, screenshots and vendor help pages, not on a
hands-on session. Tap counts for YNAB's "move money" come from YNAB's own
step list; the others are reconstructed and marked "est.".

## Splitwise

Tracks shared expenses between friends, flatmates and couples, and tells
everyone who owes whom. Free with limits (a daily cap on new expenses for
free users, ads); Pro removes the cap and adds receipt scanning, currency
conversion and charts.

| Screen | Layout and actions |
|---|---|
| Friends / Groups | One line per person or group with a single balance: "owes you 12 €" in green or "you owe 8 €" in orange |
| Group | Balance summary on top; list of expenses by month; Settle up and Balances buttons |
| Add expense | Full-screen form: with whom, description, amount, "Paid by you and split equally" sentence that opens payer and split options; Save top right |
| Settle up | Pick who pays whom, amount pre-filled with the debt, record payment |
| Activity | Feed of changes by everyone |
| Floating "Add expense" | Large button at the bottom of the main tabs |

### Flow: add a shared expense split equally (est. 3 taps plus typing)

1. Tap "Add expense" at the bottom (1). 2. Pick the group or friend (2).
3. Type description and amount; tap Save (3).

```mermaid
flowchart LR
  A[Add expense] --> W[With whom] --> F[Description + amount] --> S[Save] --> B[Balances update]
```

### Flow: settle up (est. 3 taps)

1. Open the group (1). 2. Settle up (2). 3. Confirm the pre-filled payment (3).

## YNAB

Zero-based budgeting: every unit of money gets a job. Money arrives in "Ready
to Assign" and is assigned to categories in the Plan. Overspending shows in
red and is fixed by moving money between categories. Subscription only, with
a free trial; bank import in some countries.

| Screen | Layout and actions |
|---|---|
| Plan | Ready to Assign banner on top; category groups with Assigned, Activity, Available; tap a number to edit |
| Transaction entry | Keypad-first: amount, payee, category, account, date; Save at the bottom |
| Accounts | Balances and transactions per account; approve imported ones |
| Reflect | Spending breakdown, net worth, age of money |
| Move money | From the Plan, via a category: from / to / amount |

### Flow: add a transaction (est. 4 taps plus typing)

1. Tap "+" (1). 2. Type the amount on the keypad; tap Payee and pick (2).
3. Tap Category and pick (3). 4. Save (4).

### Flow: move money between categories (YNAB's own steps, iOS: 5 taps)

1. Plan tab (1). 2. Swipe right on the category (gesture). 3. Move Money (2).
4. Choose direction and category (3, 4). 5. Set amount, Done (5).

```mermaid
flowchart LR
  P[Plan] --> C[Category] --> M[Move money] --> F[From / to] --> A[Amount] --> D[Done]
```

### How a month is summarised on one screen

YNAB: the Plan shows the month with one banner (Ready to Assign) and coloured
"Available" pills per category; details (transactions) are a tap away.
Splitwise: one total balance at the top of Friends, details per person.

## Adopt, adapt, reject

| # | Idea | Decision | Reason for Household |
|---|---|---|---|
| 1 | One balance line per person, coloured by direction (Splitwise) | Adopt | Our "who owes whom" is buried in the Money scroll; it becomes its own screen with one line per member (#156). |
| 2 | Add expense from a button at the bottom (Splitwise) | Adopt | Fits our bottom-first rule; adding an expense must take at most 3 taps plus typing (#156). |
| 3 | "Paid by you, split equally" sentence with defaults (Splitwise) | Adapt | Our expenses have a payer; the default is the signed-in person and an equal split in a household, changeable in the sheet. |
| 4 | Settle up pre-filled with the debt (Splitwise) | Adopt | Saves typing; we already compute balances. |
| 5 | Daily cap and ads for free users (Splitwise) | Reject | Open source, no paid plans in scope. |
| 6 | Zero-based "give every unit a job" (YNAB) | Reject | A method, not a layout; our budgets are simple limits per category, and changing the model is a new feature. |
| 7 | Budget list with coloured "available" per category (YNAB) | Adapt | Our budgets show used versus limit; we keep that as a compact list on the Budgets screen, coloured with AA-contrast tokens (#150). |
| 8 | Move money between categories (YNAB) | Reject (for now) | Not a feature today; could follow later. |
| 9 | Keypad-first amount entry (YNAB) | Adopt | A numeric keyboard focused on open is the fastest entry; our expense sheet opens with the amount focused. |
| 10 | Month summary as one banner plus details on tap (YNAB) | Adopt | The Money overview becomes three compact cards (month balance, bills due, savings), each opening its own screen (#156). |
| 11 | Receipt scanning as a paid extra (Splitwise Pro) | Adapt | We have receipt scanning; it stays free and becomes a bottom action leading to a saved expense in at most 4 taps. |
| 12 | Activity feed of everyone's changes (Splitwise) | Reject (for now) | New feature; live sync already shows changes in place. |

## Sources

- Splitwise on the App Store: https://apps.apple.com/us/app/splitwise/id458023433
- YNAB, moving money in your plan: https://support.ynab.com/en_us/moving-money-in-your-plan-ryyCKbBJi.md
- YNAB, getting started: https://support.ynab.com/en_us/getting-started-with-ynab-BJBFUjkUGg.md
- YNAB and Splitwise guide: https://support.ynab.com/en_us/splitwise-and-ynab-a-guide-H1GwOyuCq.md
