# The world: how it is drawn and moved in (#159)

This is the decision for the walkable world of the World tab, with the prototype that backs it. It builds on the
desk research in [`docs/research/world-apps.md`](../research/world-apps.md) (Finch and Animal Crossing, #147):
a small, cosy place the person returns to daily, with buildings that mean something, a creature that keeps them
company, and no pressure.

## Decisions at a glance

| Question | Decision |
| --- | --- |
| Drawing | Real-time 3D, low-poly, soft toon shading (`MeshToonMaterial`), flat colours, no textures beyond the avatar's |
| Camera | Fixed angle that follows the avatar, tilted about 48° down, never turning (as in Animal Crossing). A turning camera behind the avatar was rejected: the stick would change meaning as the camera turns, and buildings would hide the avatar more often |
| Stack | `@react-three/fiber` with `three`, already in the app, on the web now; on phones through `expo-gl` once measured on a device (see "Phones" below) |
| Screen | Full screen, without header or tab bar (#253). Only the stick, the action button and a small close button at the top left. No shortcuts to the app's features: the world is for play, and the app works without it. The drawing mode (full, battery saver, calm) is in Settings > Appearance |
| Controls | Stick bottom left, action button bottom right (shown only next to something to use), both 48 pt or larger; arrow keys and WASD on a computer |
| Avatar | The existing GLB figure from `src/avatar3d`, dressed by the same `dress` code; walk and idle clips are made in code on its skeleton (`src/world/walk.ts`) |
| Creatures | Low-poly shapes coloured from the creature's look; a creature follows the avatar at a short distance |
| Chests | The 3D chest models (Idle, Open, OpenIdle) replace the sprites in the world and in the opening screen; see "Chests" |
| Map | A versioned JSON shape (`WorldMap` version 2 in `src/world/map.ts`, #254): a compact island of about 140 by 112 metres (#313) with nine regions, a river with three bridges, a pier, six house plots and five dungeon gates. Trees, rocks and flowers are scattered from the map's seed (`src/world/scatter.ts`) |
| Household members | Not live in the first version; see "Household" |
| Size budget | The world may add at most **5 MB** to the app download. Today it adds 0.45 MB of building models and about 40 KB of code; three.js and the avatar models are already in the app |

## The stack, compared

| | `@react-three/fiber` + `three` (via `expo-gl` on phones) | Filament (`react-native-filament`) | Embedded engine (Unity as a library, Godot) |
| --- | --- | --- | --- |
| Speed on a mid-range phone | Unmeasured. WebGL through `expo-gl` runs on the JS thread's GL context; scenes of this size (under 50k triangles, a handful of draw calls) are expected to reach 30 fps, but this must be measured | Native renderer (Google's Filament), the fastest of the three for physically based scenes | Fast, but a second runtime and its own threads |
| App size | Nothing new: `three` (about 0.7 MB minified) and `@react-three/fiber` are already bundled for the avatar on the web; `expo-gl` adds about 1 MB native | About 4 to 6 MB native per platform | 15 to 40 MB per platform |
| Effort | Lowest: the avatar, `dress`, the GLB loader and these scenes already run; the same scene code serves web and phone | New renderer and scene API; GLB models load, but `dress`, the rig binding and the scene would be rewritten | Highest: a second project, a bridge to React Native, two build systems, and the web would need its own version |
| Reuse of `src/avatar3d` | Full | Models yes, code no | Models yes, code no |
| Web | Yes, the same code | No | Only with a separate WebGL export |

**Choice:** `@react-three/fiber` with `three`. It is the only option that reuses the avatar code and serves the web,
and it adds nothing to the download. If the device measurement below misses 30 fps on a mid-range Android, the
fallback is Filament for the phone, keeping the map format and the models.

## Phones: what was not measured

The ticket asks for frame rate and battery on one Android and one iPhone. This work was done in a cloud container
with no device, no emulator and no GPU, so **there are no device measurements**, as with the avatar spike
(decision 178). What was measured:

- The prototype runs in headless Chromium with SwiftShader (software rendering, no GPU) at about 14 to 18 fps at a
  390 by 844 window and 2× pixel ratio. Software rendering is many times slower than any phone GPU, so this only
  shows the scene works, not how fast it is.

So that the phone still has the world's purpose (shortcuts and a look at the avatar), `WorldView.native.tsx` shows
the avatar picture with the buildings as buttons until native 3D is measured. The next step, which needs a person
with devices:

1. Build a development client (`expo run:android`, `expo run:ios`), add `expo-gl`, and switch `WorldView.native.tsx`
   to the same `WorldScene` through `@react-three/fiber/native`.
2. On a mid-range Android (for example a Pixel 6a or Galaxy A54) and a recent iPhone, open Settings > About >
   World prototype, walk for 60 seconds and read the fps counter; note battery percentage before and after 10
   minutes of walking.
3. Pass: 30 fps or better on both. Otherwise lower the pixel ratio to 1, then try Filament.

## Chests

Opening chests is a screen of its own (`screens/ChestOpenScreen.tsx`, #232), without header or tab bar. On the web
the chest is its model (`src/chest3d/ChestScene.tsx`): **Idle** while the server answers, **Open** stretched so the
lid pops at the burst of the rarity (`openClipTime`), then **OpenIdle** in a loop, in front of a night sky, stars, a
stone podium, rays and motes in the rarity's colour, with 3D confetti. A piece of clothing rises out of it as its own
model; creatures and boost items are still flat pictures (see [3D-ASSETS.md](3D-ASSETS.md)). Phones, and the web
without WebGL, draw the same stage flat from the pre-rendered sprites (`chests.generated.ts`) until native 3D is
measured.

- In the world, a chest that was earned stands next to the avatar's house playing **Idle**; walking to it opens the
  chest screen with every waiting chest.

## Animations

The skeleton only had a wave. `src/world/walk.ts` adds a **walk** (thighs, shins and arms swing in opposite pairs,
the figure bobs twice a stride) and an **idle** (a slow breath), built from the bone names in `body_base.glb` and
turned from each bone's rest pose. They cross-fade on the figure's mixer. Hand-made clips in Blender
(`assets/avatar3d/avatar3d.blend`) can replace them later without touching the scene. Creatures are simple shapes
for now and hop while they catch up; they get the same idle and walk once they are rigged models.

## Map data

`WorldMap` version 2 (#254) describes the island in metres on the ground plane (x to the right, z towards the
camera):

- **Coast:** an ellipse (`half`) whose edge wobbles with a few sine waves; `inland(at)` is the distance to it.
- **Height:** `groundAt(at)`: beaches slope into the sea, the Copper hills are a few round bumps, the Highland is a
  raised plateau, and the river and ponds are cut below the sea level so the one water plane shows through.
- **Regions:** Village green, Whisperwood, Sunfall beach (within 12 m of the coast), Mistbrook (within 7 m of the
  river), Copper hills, Bloom meadow, the Orchard, Highland and Lantern grove. Any other point belongs to the nearest
  region's heart. Walking into a region shows its name for a moment.
- **Paths** link the village to every region over the bridges; nothing large grows on them.
- **Decks:** three bridges and the pier are walkable over water.
- **Plots:** six house plots around the plaza; plot 0 is the person's own (its door shows "Go inside").
- **Dungeon gates:** five arches (`dungeons`, keys owned by the server's dungeons). Walking up to one shows "Enter"
  and calls `onDungeon(key)`; the dungeons themselves are their own feature.
- **Scatter:** about 1,300 trees, rocks, bushes, flowers, mushrooms and reeds, from a seeded random source, so every
  device sees the same island. They are drawn as one instanced mesh per part, so they cost a few draw calls.
- **Walking:** the avatar is kept out of water (except on decks) and glides around round obstacles (trees, rocks,
  houses, gate pillars) found through a grid of buckets.

Development builds have a bird's-eye view on Settings > About > World prototype.

## Things to do (#256)

Walking up to something shows what the action button does. Each spot gives once a day (the server's UTC day) and
looks used until then; what is found goes into the pocket on the server (#255), shown from the bag at the top right.

| Spot | Where | Gives |
| --- | --- | --- |
| Shake tree | fruit trees in the Orchard | apple, orange or pear (the tree's fruit disappears) |
| Pick | flowers everywhere, most in Bloom meadow | a flower of its colour |
| Pick up | shells on Sunfall beach | scallop, conch, sand dollar or coral |
| Chop | pines and oaks in Whisperwood | softwood or wood |
| Break | rocks in the Copper hills | stone, clay or copper ore |
| Pick | glowing mushrooms in Lantern grove | glowcap |
| Dig | six cracks in the ground, somewhere else every day | a fossil |
| Fish | from the beach or pier (sea), a river bank or the pond | the place's fish; moonfish and catfish only at night; five catches per water a day |

Fishing: the line is cast, a bite comes after 1.5 to 5 seconds and lasts 0.9 seconds; pressing "Reel in" during the
bite catches the fish, too early or too late lets it go. The rules are in `src/world/gather.ts`.

## Houses (#257)

Every person has a house on plot 0 of the village; household members' houses stand on the next plots. Walking up to
your door shows "Go inside", to a member's door "Visit (name)".

- **The room:** 12 by 12 tiles (#315) of 0.8 m with two walls, seen from a fixed corner. A new person moves into a furnished
  room (single bed, workbench, floor lamp, round rug, round table, two chairs).
- **Decorate:** tap a piece to turn, move or put it away; pick an owned piece from the tray and tap a tile to place
  it (a piece that would stick out is pulled back into the room). Pieces may stand on rugs but not on each other.
  Wallpaper (8) and floor (8) are free. Every change is saved at once; the server checks it and a refusal goes back.
- **Craft (the app no longer shows it, decision 254):** 24 pieces, each from items of the pocket (`apps/server/src/house.rs`): wood and softwood from the forest,
  stone, clay and copper from the hills, flowers, fruit, shells, fish, fossils and glowcaps. A fish tank needs a koi,
  a fossil display one of each fossil, a moon lamp a moonfish, so the rarer finds matter.
- **Visiting:** a member's house opens read-only. The server shows it only to someone who shares a household.
- **Phones:** until native 3D is measured, the house is a flat plan from above with the same tapping.

## Household

Not live in the first version: live positions need a realtime channel, presence and conflict rules that the app does
not have. Instead, members of the current household stand in front of the houses as still figures with their own
avatar, refreshed when the world opens; tapping one shows their name and what they did today.

## Sketches

```mermaid
flowchart TB
  subgraph Island["First village (round island)"]
    K["Kitchen house<br/>→ Kitchen"] --- P((Plaza<br/>avatar starts))
    M["Farm house<br/>→ Money"] --- P
    L["Library house<br/>→ Library"] --- P
    C[["Chest by the house<br/>Idle → Open"]] -.- P
  end
  P --- B[Beach and water]
```

- **First village:** three buildings around a plaza, trees and a short fence on the beach side. Walking to a door
  shows its button; going in opens that part of the app, as a shortcut.
- **No shortcuts (#253):** buildings used to open Kitchen, Money and Library. They no longer do: the world has no
  buttons that lead to the household's features.
- **Day and night:** the light follows the device's clock: warm light in the morning, blue dusk after sunset, lamps on
  at night. "Reduce motion" keeps the camera from gliding.
- **Creature interaction:** the creature follows; standing still near it shows "Pet", which plays a happy hop and
  counts toward the daily quest. Creatures from chests appear around the village.

## The prototype

- `src/world/map.ts` (the village and door reach), `motion.ts` (stick, step, follow, ease), `walk.ts` (clips), all
  tested; `WorldScene.tsx` (the live scene), `WorldView.tsx` (stick, action button, fps), `WorldView.native.tsx`
  (the phone's still version), `Prototype.tsx` (Settings > About > World prototype, development builds only).
- Controls are thumb-sized: the stick is 112 pt wide at the bottom left, the action button 72 pt at the bottom right.
