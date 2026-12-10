# Tiimo: UI and UX analysis

Part of the redesign (epic #142, ticket #143). Tiimo is a reference, not a
template: this document says what we take, change or leave out for Household.
No artwork, names or text from Tiimo are copied into the app.

## Method and version

- App: Tiimo (tiimo ApS), iOS, version 3.74.1 as listed on the App Store on
  2026-12-10; Android exists with the same feature set. Awards: iPhone App of
  the Year 2025, Editors' Choice.
- **Limit of this analysis:** it was written by an agent that cannot install
  apps on a phone. It is built from the App Store listing and its release
  notes, the store screenshots and Tiimo's public help material, not from a
  hands-on session. Tap counts are reconstructed from those screens and are
  marked "est.". Someone with a phone should walk the flows once and correct
  the counts; the adopt / adapt / reject decisions do not depend on the exact
  numbers.

## What Tiimo is

A visual day planner first built for neurodivergent people (ADHD, autism). The
day is a coloured, vertical timeline of blocks, each with an icon or emoji, a
colour and a duration. A focus timer, routines with sub-steps, widgets, an AI
"co-planner" and a to-do inbox sit around it. Free: basic planner, 1 profile,
limited AI. Pro (subscription, 7-day trial on the yearly plan only) unlocks
the rest and the web app. Family sharing of up to 5 profiles.

## Screens

| Screen | Layout | Actions | Navigation | Look and tone |
|---|---|---|---|---|
| Today (timeline) | Week strip at the top; day split into Morning, Afternoon, Evening (collapsible); each activity a rounded block, height loosely tied to duration, with icon, title, time | Tap a block to open it; tick circle on the block; drag to move; "+" floating at the bottom right | Bottom tab bar (Today, To-do, Focus/Timer, more) | Pastel colour per activity, large rounded type, plenty of white space; text is short, warm and second-person |
| Activity detail | Sheet over the timeline: icon, title, time, duration, checklist of sub-steps, notes | Start (opens focus timer), Edit, Done | Swipe down to close | Same colour as the block fills the sheet header |
| Add / edit activity | Bottom sheet: title, icon picker, colour, start time, duration, repeat, sub-steps, reminders | Save at the bottom of the sheet | Sheet; Cancel top left | Icon and colour chosen visually; few words |
| To-do inbox | One list, grouped by AI priority or user groups | Quick add field at the bottom; drag a to-do into the day | Tab | Brain-dump framing: "get it out of your head" |
| Focus timer | Full screen: a large shrinking circle or bar, the activity's icon, sub-steps below | Pause, add time, done; big buttons at the bottom | Back to the timeline when finished | Calm animation, no ticking numbers by default |
| Routines | A routine is an activity with ordered sub-steps; can be repeated | Tick each step; start a timer per step | From the timeline row | Step list with a progress indicator |
| Co-planner (AI) | Chat-like screen; suggestions shown as task cards | Accept, edit, choose which to create; photo of a paper list becomes tasks | Tab or button on Today | Friendly, short replies |
| Widgets | Home and lock screen: next activity and timer; resizable XL size | Tap opens the app at the activity | — | Same colour coding |
| Onboarding | One question per screen (what brings you here, focus struggles, preferred day start), then a plan preview, then the paywall | Large "Continue" at the bottom | Linear, back arrow top left | Personal and reassuring |
| Paywall | Full screen early in onboarding, yearly plan pre-selected with the trial | Start trial (bottom), small close control | Close leads to the free app | Feature list with ticks |

Empty states: an empty day shows a short invitation and one button to add the
first activity. Errors are rare in the screens shown; sync errors appear as a
small banner.

## Main flows

### A. First start to a planned day (est. 9 taps plus typing)

1. Open the app, tap Continue on the welcome (1).
2. Answer three or four one-question screens (4).
3. See the plan preview, tap Continue (5).
4. Paywall: tap the close control or start the trial (6).
5. Allow notifications or skip (7).
6. Land on Today; tap "+" (8).
7. Type a title, tap Save (9).

```mermaid
flowchart LR
  W[Welcome] --> Q[Quiz 3-4 screens] --> P[Plan preview] --> PW{Paywall}
  PW -- close --> N[Notifications] --> T[Today]
  PW -- trial --> N
  T -- plus --> S[Add sheet] -- save --> T
```

### B. Add an activity (est. 2 taps plus typing)

1. Tap "+" at the bottom of Today (1).
2. Type a title; time and icon have defaults; tap Save (2).

### C. Complete an activity (1 tap)

1. Tap the tick on the block. The block fills, a short celebration animation
   plays and a sound can play.

### D. Run a focus session (est. 3 taps)

1. Tap the block (1). 2. Tap Start (2). 3. When the timer ends, tap Done (3).

```mermaid
flowchart LR
  T[Today] -- tap block --> D[Detail sheet] -- Start --> F[Focus timer] -- Done --> T
```

### E. Move an activity to another time (1 long press and a drag)

1. Long press the block, drag it to a new slot, release.

### F. Turn a paper list into tasks (est. 4 taps)

1. Open the co-planner (1). 2. Tap the camera (2). 3. Take the photo (3).
4. Tap "Create" on the suggested tasks (4).

## Free versus paid

The free tier keeps the planner usable; the paywall in onboarding is the
loudest moment. Pro gates most AI use, more profiles and the web app.

## Adopt, adapt, reject

| # | Tiimo idea | Decision | Reason for Household |
|---|---|---|---|
| 1 | Day as one timeline split into Morning, Afternoon, Evening | Adopt | Our Today needs to show tasks, meals, bills and events together; time sections make a mixed list readable (ticket #152). |
| 2 | Week strip above the day | Adopt | Planning meals and bills is weekly; one tap to another day is enough, no month view needed (#152 scope). |
| 3 | Colour and icon per activity | Adapt | We colour by item kind (task, meal, bill, event) and show the space with a chip, because households mix people; per-item custom colours would clash with space colours. |
| 4 | "+" at the bottom of the screen opening a sheet | Adopt | Matches our principle of primary actions in the thumb zone; becomes the centre Add button (#153). |
| 5 | One-tap tick with a celebration | Adapt | We keep the instant tick and add an undo toast; the reward goes to quests and the world instead of a confetti-only moment (#152, #160). |
| 6 | Full-screen focus timer | Adapt | We reuse the idea for cooking mode and routines (big buttons at the bottom, screen stays on); a general focus timer is a new feature and out of scope. |
| 7 | Drag to move a block in time | Adopt | Rescheduling a task or meal is common and should not need an editor (#152). |
| 8 | Routines with ordered sub-steps | Adopt | We already have routines; starting one from its Today row is the missing link (#152). |
| 9 | One question per onboarding screen | Adopt | Our onboarding is one long form; short steps with the button at the bottom (#158). |
| 10 | Hard paywall during onboarding | Reject | We are open source and self-hosted with no paid plan in scope; a paywall would block the first-run goal of reaching Today in 6 taps (#158). |
| 11 | AI co-planner chat | Reject (for now) | New feature, not in today's app; the epic excludes new features except the world. |
| 12 | Photo of a paper list becomes tasks | Reject (for now) | Also new; our receipt scan covers the one photo flow we have. |
| 13 | Calm pastel look, short warm text | Adapt | Fits a household app; our design system ticket (#150) defines the palette with WCAG AA contrast, which pastel text often misses. |
| 14 | Widgets for the next item | Reject (for now) | Useful later; not part of today's feature set and needs native work per platform. |

## Sources

- App Store listing, Tiimo (version 3.74.1, release notes, pricing, awards):
  https://apps.apple.com/us/app/id1480220328
