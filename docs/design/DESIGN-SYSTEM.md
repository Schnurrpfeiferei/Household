# Kiesel: the Household design system

Status: draft, used by the mobile app. The values live in
[`tokens.json`](../../apps/mobile/src/ui/tokens.json), which the app imports
directly; the tables here describe them. [preview.html](preview.html) is
the original sketch with its own copy of the values (open in a browser; fonts
load from Google Fonts).

## Principles

1. **Paper, not panels.** Warm background, few borders, room to breathe.
2. **Two voices.** Serif says what (a meal, a chore). Sans says how (labels,
   buttons, numbers).
3. **Soft, then solid.** Content on soft shapes; the main action is solid ink,
   one per surface.
4. **Colour names the area.** Always together with an icon or a word.

## Colour

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `paper` | `#f5f2eb` | `#151411` | app background |
| `surface` | `#fffdf9` | `#211f1b` | cards, pebbles, sheets |
| `sunken` | `#ebe6dc` | `#0e0d0b` | sidebar, tracks, quiet buttons |
| `ink` | `#1d1b18` | `#f3efe6` | text |
| `ink-soft` | `#5c574e` | `#b4ad9f` | secondary text |
| `line` | `#ddd6c8` | `#37342d` | decorative dividers only |
| `control` | `#857d6f` | `#847d70` | outlines that identify a control |
| `inverse` | `#1d1b18` | `#f3efe6` | main action, selection, hints |
| `on-inverse` | `#fbf8f1` | `#1d1b18` | content on `inverse` |
| `focus` | `#2457c5` | `#8db1ff` | focus ring |
| `danger` | `#a3202a` | `#ff8d93` | errors |

| Area | Light text / wash | Dark text / wash |
| --- | --- | --- |
| `recipes` | `#a63a1e` / `#f9ddd2` | `#ff9d80` / `#43231a` |
| `cooking` | `#7d5200` / `#fae7b5` | `#f2c45c` / `#3d2f0c` |
| `money` | `#2f6143` / `#d8e8d8` | `#94cfa5` / `#1c3426` |
| `home` | `#6a3f8f` / `#e9dcf3` | `#cba6ee` / `#332544` |

An area's text colour goes on its own wash, `surface` or `paper`.

## Type

| Style | Face | Size / line | Weight |
| --- | --- | --- | --- |
| display | Newsreader | 40 / 43 (33 on phones) | 400 |
| title | Newsreader | 26 / 30 | 500 |
| item | Newsreader | 20 / 25 | 500 |
| note | Newsreader italic | 15 / 21 | 400 |
| body | Figtree | 15 / 22 | 400 |
| label | Figtree | 13 / 17 | 600 |
| meta | Figtree | 12.5 / 17 | 500 |

Italic marks the one word that matters in a headline. Sizes are logical units
and follow the platform's text-size setting.

## Space, shape, depth, motion

- Space: 4, 8, 12, 16, 24, 32, 48, 64.
- Radius: small 10 (inputs), medium 18 (hints), large 28 (cards), pill.
- Pebble: corners 52, 40, 56, 36 (top-left clockwise). For hero items only, at
  most three in view per column.
- Depth: flat (1 px `line`) or lifted (one soft, warm shadow). No other levels.
- Motion: 120 ms press, 240 ms sheet, `cubic-bezier(.2,.8,.2,1)`; none when
  reduced motion is set.

## Components

| Component | Rule |
| --- | --- |
| Button | Pill, 44 high (34 small). Solid, quiet, outline. Disabled is dashed and says why. |
| Pebble | One item: area chip, serif name, italic note, one action. Optional token top right. |
| Token | Small count with its unit written out ("35 min"). Never a bare number. |
| Card | Lists and summaries. `wash` variant for one highlighted item. |
| Chip | Area icon plus word. Not a button. |
| Checklist row | Whole row toggles, 48 high; done is a tick and a strike-through. |
| Field | Visible label, `control` outline. Errors: thicker outline, icon, text. |
| Segmented control, week strip | One selected item, shown by an inverse fill. |
| Meter | Budget or step progress, with the values also in text. |
| Hint | Inverse card for one suggestion, always dismissible, at most one per screen. |
| Sentence composer | A new item as a sentence with tappable blanks. A plain form stays available. |
| Navigation | Phone: four tabs (Today, Kitchen, Money, Home), with Profile and Settings as buttons at the top. Desktop: sidebar, with Profile and Settings at its foot. |

## Layout

- Phone (under 600): one column, 16 gutter, bottom tabs.
- Tablet (600 to 1023): sidebar and one column.
- Desktop (1024 up): sidebar 232, content, side panel 340 from 1200 up.
- Desktop shows more at once; it does not scale up the phone. Every action works
  by keyboard.

## Accessibility

Text is at least 4.5:1 and control outlines and focus rings at least 3:1, in
both themes. Targets are at least 44 high (34 for small buttons and 36 for
segments, which need spacing around them). Controls expose role, name and state.

## In the app

`apps/mobile/src/ui/kit.tsx` turns the tokens into styles and components
(`Text`, `Button`, `IconButton`, `Card`, `Field`, `Choice` as segments, `CheckBox`,
`Icon`), with the light and dark palettes switched by `applyScheme`. Fonts load
through `expo-font` from `apps/mobile/assets/fonts`. Home draws the phone layout
(four tabs, Profile and Settings as buttons at the top) under 600 and the sidebar
layout from 600 up.

Not built yet: the sentence composer, the side panel of wide screens, the
pebble shape and the hint. Headlines do not apply letter spacing.

## Provenance and open points

- The direction (warm paper, serif voice, soft shapes) was inspired by the public
  App Store images of a habit app. No assets, wording or code were taken. The
  palette, type choice, shapes and icons are our own; the icons were drawn for
  this project (path data in `tokens.json`).
- Fonts, under the SIL Open Font License 1.1, with their licence texts beside
  them in `apps/mobile/assets/fonts` and shipped in the app:

  | Files | Source | Commit |
  | --- | --- | --- |
  | Newsreader 16pt Regular, Medium, Italic | `github.com/productiontype/Newsreader`, `fonts/static/ttf` | `cfcb4f7af0e52c25e8df2a2431814c8e5fe2e155` |
  | Figtree Regular, Medium, SemiBold, Bold | `github.com/erikdkennedy/figtree`, `fonts/ttf` | `032dfa7fe219ef3a02890d6d3add84eacc9aebfe` |

- Open: "Kiesel" is a working name.
- The avatar, the figure that stands for a person, is described in [AVATAR.md](AVATAR.md).
