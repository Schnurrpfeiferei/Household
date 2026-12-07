# The avatar

Status: first version (#120). A human figure that stands for the person in the
app: it greets in onboarding and shows where the person is shown (Today, profile).

## Art style

- Flat shapes with no outline on the body, drawn as SVG paths in a view of 100 by
  120. Rounded, friendly and a little simple, in the spirit of the creatures, so that
  the creatures that stand beside it look like they belong to it.
- The skin and hair use fixed colours, in light and dark mode alike, so a person looks
  the same on every screen. Clothes and equipment use their own colours with a thin
  darker line. The figure stands on nothing: screens give it a card or a round
  background of `colors.sunken`.
- It does not move. There is no idle animation, so "reduce motion" has nothing to
  switch off. The chest opening animation has its own handling.
- Screen readers get one label ("Your avatar"); the creatures beside it are one
  group with their names.

## What a person chooses

At the start, the base look has four parts, each a short list of options:

| Part | Options |
| --- | --- |
| Skin | light, fair, tan, brown, deep |
| Hair style | short, long, curly, bun, bald |
| Hair colour | black, brown, blonde, red, gray |
| Face | smile, grin, calm |

Skin and hair colour are swatches (their names are the accessibility labels); the
other two are segmented choices. Changing the base look is free and needs no chest.

## Equipment and slots

| Slot | Where | First items |
| --- | --- | --- |
| Head | hats, on top of the head | cap, chef hat, crown |
| Face | glasses, on the eyes | round glasses, sunglasses, star shades |
| Outfit | tops, on the torso (a cape is drawn behind it) | T-shirt, apron, cape |

One item per slot. More slots (and more options) can follow as catalog data. The
items have the four rarities of the creatures, and rarer items are more elaborate.

## How everything fits every look

Equipment is positioned from fixed anchors on the body (the head ellipse, the eyes,
the torso top), never from the base look, and the layers are always drawn in the same
order: a cape, hair behind the head, the torso and outfit, the neck, the head, the
face, hair in front, glasses, the hat. A test draws every item on every combination of
the base look and checks that nothing leaves the view.

## In the editor

A preview with the creatures beside it, the base look, and one card per slot with the
items the person found, rarer first. Items not found yet are dimmed silhouettes with
no name. Tapping a found item puts it on (or takes it off when it is worn). The
reveal of an equipment chest shows the new item on the person's avatar and offers
"Put it on".

## Open

- No check on very small sizes of the figure in lists.
- Other people's avatars are not shown yet (out of scope for #120).
