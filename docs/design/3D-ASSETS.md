# 3D assets: what exists and what is missing

The chest opening (#232), the battle arena, the island and the houses draw live 3D
models on the web. This page lists, for everything a chest can hold or show, whether a 3D model
exists. Anything without a model is still drawn flat (SVG) on top of the 3D scene.
Update it when a model is added.

| Group | Have 3D | Missing 3D |
| --- | --- | --- |
| Chests | 3 models for all 5 kinds | a silver and a golden chest of their own (optional) |
| Clothing and hair | all 18 models, every colour | none |
| Faces | all 6 | none |
| Creatures | all 21 species (#306), 16 of them rigged | battle clips; rigs for the 5 still ones |
| Boost items | all 9 (#311) | none |
| Battles and dungeons (#262, #311) | 5 entrances; a 3D arena per dungeon built in code around its entrance; hit effects in code | 5 guardian looks, per-move creature battle clips |
| The island (#254, #256, #279, #311) | 4 houses, fence, 13 nature props, fountain, bridge, pier, dig spot | 31 item icons, 6 avatar clips |
| Houses (#257, #279, #311) | all 24 furniture pieces | room shell, 8 floors, 8 wallpapers (tinted in code) |
| Opening background | built in code (sky, stars, podium, rays, motes) | none needed |

## Chests

Models in `apps/mobile/assets/chest/export`, built by the Blender scripts beside them.
Each has the clips `Idle`, `Open` and `OpenIdle` and the same node names, so one piece
of code plays them all (`src/chest3d/`).

| Chest kind | Model | Status |
| --- | --- | --- |
| `wooden` | `chest_creature.glb` | have |
| `silver` | `chest_creature.glb`, rail recoloured `#b9c2cc` | have; a model of its own would look more distinct |
| `golden` | `chest_creature.glb`, rail recoloured `#f2c14e` | have; a model of its own would look more distinct |
| `clothing` | `chest_cloth.glb` | have |
| `boost` | `chest_utility.glb` | have |

## Clothing, hair and faces

Every item of `apps/mobile/assets/avatar3d/export/manifest.json` has a model; colours
are a swatch or a texture on the same model. The opening shows the dropped piece on its
own, turning, from these models.

| Slot | Models (colours) |
| --- | --- |
| hair | `hair_braids`, `hair_short`, `hair_buns`, `hair_spiky` |
| top | `top_tank`, `top_bunny_tshirt`, `top_hoodie`, `top_open_hoodie`, `top_plain_tshirt`, `top_striped_tshirt`, `top_varsity_jacket` (4 each) |
| bottom | `bottom_briefs`, `bottom_jeans`, `bottom_cargo`, `bottom_overalls`, `bottom_skirt` (4 each) |
| shoes | `shoes_baby`, `shoes_sneakers` (4 each) |
| face | `face_friendly`, `face_laughing`, `face_curious`, `face_sleepy`, `face_cheeky`, `face_determined` |

## Creatures

Every species has a model made with Tripo (Smart Mesh P1.0, #306) from the prompt in
`apps/mobile/assets/creatures/prompts.json`. The designs are new, so the names shown
changed too; the keys did not (decision 249). `node apps/mobile/scripts/creatures.mjs
<folder>` shrinks Tripo's GLBs into `assets/creatures/export` (512 px JPEG texture, about
4.8 MB for all 21), and `node apps/mobile/scripts/render-creature-sprites.mjs` draws the
pictures that phones and every flat place show (`assets/creatures/sprites`).

Rigged models carry Tripo's preset clips. The app names them `idle`, `walk` and `jump`
whatever Tripo called them (`src/creatures3d/clips.ts`) and plays walks on the spot. A
model without an idle stands with a slowed walk; one without a jump, or without any
clip, hops in code. The world's companion idles, walks while it catches up and jumps when
it sets off; the chest opening plays the idle and one jump.

| Species | Name (en) | Rarity | Element | Rig and clips |
| --- | --- | --- | --- | --- |
| mossling | Turnipad | common | plant | none (rig broke: still model) |
| puddlefin | Axobloop | common | water | biped: idle, walk, jump |
| crumbbug | Acornet | common | plant | hexapod: walk |
| dustbunny | Dandelop | common | plant | biped: idle, walk, jump |
| sprouty | Tulipip | common | plant | none (rig broke: still model) |
| pebblet | Pebbadillo | common | plant | quadruped: walk |
| drizzlet | Drizzpurr | common | water | none (floats) |
| wickling | Coalpup | common | fire | quadruped: walk |
| kettlefox | Pandember | rare | fire | none (rig broke: still model) |
| ladlepup | Shelloo | rare | water | aquatic: swim |
| breadwing | Frondmoth | rare | plant | none (flies) |
| thimbleowl | Hootbloom | rare | plant | biped: idle, walk, jump |
| pantrycat | Smolynx | rare | fire | quadruped: walk |
| saltwhale | Coralune | rare | water | aquatic: swim |
| hearthdrake | Basaltor | epic | fire | biped: idle, walk, jump |
| cinderkit | Phoenip | epic | fire | biped: idle, walk, jump |
| tidelantern | Glimmerfin | epic | water | aquatic: swim |
| gildedstag | Grovetoise | epic | plant | quadruped: walk |
| ember_wyrm | Solwyrm | legendary | fire | serpentine: slither |
| aurora_stag | Borealune | legendary | water | quadruped: walk |
| hearthkeeper | Magmane | legendary | fire | quadruped: walk |

Still missing: battle clips (see Battles), and rigs for kettlefox, mossling and sprouty,
whose automatic rigs bent them out of shape.

## Boost items (#311)

Each of the 9 items is a still Tripo model (Smart Mesh P1.0, about 1k triangles, 256 px
texture) in `assets/world/export/`, keyed like the item. The chest opening raises and
turns it like clothing (`loadBoost` in `ChestScene.tsx`); `BoostArt` stays for the flat
stage and the lists.

## Battles and dungeons (#262, #311)

The battle screen is a 3D arena on the web (`src/battle3d/`): the ground and the two
standing rings are built in code in the dungeon's colours, its entrance model stands
behind, and both creatures are their 3D models. Every move plays in 3D: a strike
lunges and hops at the foe and throws sparks; an element burst throws a glowing orb in
the element's colour; brace raises a shield bubble; the heart move sends up hearts; a
hit flashes red and shakes; a faint topples and fades; a creature sent in lands in a
puff. The effects are meshes made in code, so they need no files. Phones keep the flat
pictures until native 3D is measured (#160).

| Asset | State |
| --- | --- |
| Dungeon entrances | all 5 (`mossy_burrow`, `tide_cave`, `ember_hollow`, `sky_spire`, `night_garden`), used on the island and behind each arena |
| Battle arenas | built in code from the entrance; no model needed |
| Hit effects | built in code |
| Guardian looks | missing: a guardian is its species drawn 1.35 times bigger |
| Creature battle clips | missing: moves use the idle, walk and hop clips and code motion |

## The island and houses (#279)

Everything below has a Tripo model (Smart Mesh P1.0) in `assets/world/export/`, made
from the prompts in `assets/world/prompts.json` and shrunk by
`scripts/world-models.mjs`, which also keeps the list in `src/world/modelFiles.ts`.
Nature is drawn by `src/world/Props.tsx` (one instanced mesh per mesh of a model),
built things by `src/world/Landmarks.tsx` and furniture by `Piece` in
`src/world/HouseScene.tsx`; the placeholder shapes stay for while a model loads. A fruit
tree is the oak's model with the placeholder's fruit, because its own model looked
wrong. Most of Tripo's furniture, the houses and the gates face +x; `src/world/models.ts`
turns those a quarter (`FRONT_ALONG_X`). The room shell, floors and wallpapers stay
coloured in code. Sizes are metres; the avatar is
about 1.6 m tall. Nature is drawn hundreds of times, so its budgets are small and each
model should be one mesh with vertex colours (instancing needs one geometry per part).

### Nature (instanced, about 1,300 on the island)

| Asset | Variants | Size | Needs | Budget |
| --- | --- | --- | --- | --- |
| Pine | 1 (scaled 0.8 to 1.4) | 3.5 m tall | trunk and crown as two parts | 300 triangles |
| Oak | 1, crown tinted from 5 greens | 3.2 m | trunk and crown | 300 |
| Fruit tree | 1, plus a fruit cluster part in apple red, orange and pear green | 3 m | fruit as its own part: it disappears when shaken | 400 |
| Palm | 1 | 3.2 m | slight lean | 300 |
| Rock and boulder | 1 each, 5 tints | 0.8 m and 2.2 m | | 100 and 200 |
| Bush | 1, 5 greens | 0.9 m | | 150 |
| Flower | 1, petals in pink, yellow, white, violet, orange | 0.4 m | stem and head as two parts | 60 |
| Glowcap mushroom | 1, cap in 5 glow colours | 0.4 m | cap unlit (it glows at night) | 80 |
| Reed clump | 1 | 1.2 m | | 60 |
| Shell | scallop, conch, sand dollar, coral | 0.2 m | lies on sand | 60 each |

### Landmarks

| Asset | Count | Size | Budget |
| --- | --- | --- | --- |
| Plaza with fountain | 1 | 12 m across | 3k triangles |
| Bridge | 1 (used 3 times) | 9 × 3.2 m deck with rails | 800 |
| Pier | 1 | 16 × 3 m on posts | 1k |
| Dig spot | 1 | 0.9 m cross of cracked earth | 50 |
| House exterior | 2 more, so the six plots differ | about 3 m tall, door facing +z | 4k each, 400 KB |
| Dungeon gates | see Battles and dungeons (#262) | | |

### Houses

| Asset | Count | Needs | Budget |
| --- | --- | --- | --- |
| Room shell | 1 | 6.4 × 6.4 m floor, back and left wall 2.6 m high, a window on the back wall, a door frame at the front | 1k triangles |
| Floors | 8: `oak`, `birch`, `walnut`, `tiles_white`, `terracotta`, `carpet_blue`, `moss`, `stone` | tiling texture 256 px or a material | 64 KB each |
| Wallpapers | 8: `cream`, `mint`, `rose`, `sky`, `sage`, `lilac`, `wood_panel`, `night` | tiling texture 256 px or a material | 64 KB each |
| Furniture | 24, the keys of `apps/server/src/house.rs` | footprint in 0.8 m tiles (bed 2 × 3, sofa 3 × 1…), origin at the centre of the footprint, front facing +z; lamps with an unlit glowing part | 1.5k triangles, 150 KB each |

Furniture keys: `bed_single`, `bed_double`, `table_round`, `table_long`, `chair`,
`stool`, `armchair`, `sofa`, `bookshelf`, `dresser`, `workbench`, `lamp_floor`,
`plant_pot`, `flower_vase`, `fruit_bowl`, `shell_lamp`, `fish_tank`, `fossil_display`,
`fireplace`, `stove`, `glowcap_lamp`, `moon_lamp`, `rug_round`, `rug_long`.

### Items and animations

| Asset | Count | Where | Needs |
| --- | --- | --- | --- |
| Item icons | 31, the keys of `apps/server/src/world.rs` (fruit, flowers, shells, wood, stone, clay, copper ore, fossils, glowcap, 10 fish) | pocket sheet and crafting recipes | 128 px pictures rendered from small models, or flat SVG in the same style |
| Avatar clips | 6: `Shake`, `PickUp`, `Chop`, `Break`, `Dig`, `Cast` (with `Reel`) | world actions | on the avatar's skeleton, under 1.5 s each; a rod and a tool as small attachments |
| Fishing bobber | 1 | water while fishing | bobs, dips on a bite |

### Town pieces (#314)

29 more Smart Mesh P1.0 models, placed by people in the town editor (`src/features/town.ts`
lists their footprints, `crates/game/src/town.rs` the catalogue): houses `house_manor` (the
player's own, enterable), `house_windmill`, `house_bakery`, `house_tower`,
`house_treehouse`, `house_mushroom`, `house_lighthouse`; village `fence`, `lamp_post`,
`bench`, `well`, `market_stall`, `mailbox`, `signpost`, `barrel`, `crate_stack`, `cart`,
`campfire`, `creature_statue`, `picnic_table`; garden `flower_bed`, `hedge`, `haybale`,
`garden_arch`, `scarecrow`, `pumpkin_patch`; nature `cherry_tree`, `birch`,
`maple_autumn`. Those that face +x are in `FRONT_ALONG_X`.

## Adding a model

Export a GLB next to the others, add it to the `require` list the app loads it from
(`src/chest3d/ChestScene.tsx` for chests, `src/avatar3d/models.ts` for clothing), and
draw it in `Reward` of `ChestScene.tsx` instead of the flat picture. World models (nature,
landmarks, gates, furniture, boost items) go through `node scripts/world-models.mjs
<folder of raw Tripo GLBs>`, named by their key in `assets/world/prompts.json`. Phones show
pictures rendered from the models until native 3D is measured on a device (#160).
