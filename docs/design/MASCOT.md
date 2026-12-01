# Knolle: the Household mascot

Status: draft. Chosen on 2026-12-01 as the only mascot. A cat, a kettle, a
pebble and a family with one character per area were tried and dropped. The
apps show Knolle in the profile wizard, "hello" on its first screen and "all
done" on its last, and "hello" on an opened household invite.
[mascot-preview.html](mascot-preview.html) holds the drawing and the animations
(open in a browser; fonts load from Google Fonts).

## Character

Knolle is a potato: patient, curious and a little playful. It keeps you
company, and never nags or blames.

## Look

Flat shapes, no gradients. A lopsided potato body with a few dimples, two small
feet, dot eyes, pink cheeks and a simple mouth. Hands appear only when a move
needs them.

| Part | Colour (both themes) |
| --- | --- |
| Body | `#dcae68` |
| Feet, hands, dimples | `#b5813f` |
| Eyes, mouth | `#1d1b18` |
| Cheeks, at 55 % opacity | `#e4735a` |
| Chef hat | `#fffdf9`, outline `#4a443a` |

These colours are not in `design/tokens.json` yet.

## Chef hat

Knolle wears a chef hat in Cooking and nothing on its head anywhere else. Moves
that belong to no area (waving, sleeping, failing) keep the hat while Cooking is
on screen.

## Feeling alive

- Knolle always breathes and blinks at uneven intervals.
- Left resting, it fidgets every few seconds with a move picked at random.
- Its face turns towards the pointer.
- A tap gets a random reaction.
- After 30 seconds without input it falls asleep, and input wakes it.
- Entering Cooking drops the chef hat onto its head.

## Moves

The preview is the reference for each move's drawing and timing.

| Area | Moves |
| --- | --- |
| Any | resting, hello, looking around, little hop, wiggle, yawn, sneeze, giggle, roll over, dance, all done, thinking, oh no, asleep, waking up |
| Cooking | stirring, tasting, flipping a pancake, timer rings |
| Recipes | reading, dinner idea, searching, dreaming of food |
| Money | coin toss, high five, counting, dropping a coin in |
| Home | sweeping, watering, fixing, folding laundry |

## Rules for use

- At most one Knolle on a screen.
- Knolle never carries information alone: text says what happened.
- Knolle is decoration, so screen readers skip it in the apps.
- With reduced motion set, it holds still.
- A move never delays an action.
- It moves for longer than five seconds beside other content, so each app needs
  a way to stop it.

## Open points

- The name "Knolle" has not been checked for trademarks.
- App icon: needs a simpler drawing for 24 px and below.
- Shells: `crates/core/src/mascot.rs` computes the frames of "hello" and "all
  done", and every app paints them. Each plays once and holds its last pose, so
  nothing needs stopping; "Feeling alive" is not built.
- Battery use of a mascot that never rests has not been measured.
- Dark theme: the colours have not been tuned for it.

## Provenance

Drawn and animated for this project with Claude (an AI model), as SVG shapes
written by hand. No assets, wording or code were taken from another product.
