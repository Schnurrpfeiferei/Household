# 3D assets: what exists and what is missing

The chest opening (#232) draws the chest and a piece of clothing as live 3D models on
the web. This page lists, for everything a chest can hold or show, whether a 3D model
exists. Anything without a model is still drawn flat (SVG) on top of the 3D scene.
Update it when a model is added.

| Group | Have 3D | Missing 3D |
| --- | --- | --- |
| Chests | 3 models for all 5 kinds | a silver and a golden chest of their own (optional) |
| Clothing and hair | all 18 models, every colour | none |
| Faces | all 6 | none |
| Creatures | all 21 species (#306), 16 of them rigged | battle clips; rigs for the 5 still ones |
| Boost items | none | all 9 items |
| Battles and dungeons (#262) | none (placeholders) | 5 entrances, 5 arenas, 5 guardian looks, 5 hit effects, creature battle clips |
| The island (#254, #256, #279) | houses (`house`, `farm_house`), fence | 12 nature props, fountain, bridge, pier, dig mark, 2 more house exteriors, 31 item icons, 6 avatar clips |
| Houses (#257, #279) | none (placeholders) | room shell, 8 floors, 8 wallpapers, 24 furniture pieces |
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
changed too; the keys did not (decision 246). `node apps/mobile/scripts/creatures.mjs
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

## Boost items: all missing

Drawn in code by kind (`BoostArt`). None has a 3D model; a still model each is enough,
the opening turns it.

| Item | Kind |
| --- | --- |
| berry_snack | food |
| hearty_stew | food |
| xp_potion | potion |
| great_xp_potion | potion |
| grand_xp_elixir | potion |
| health_tonic | booster |
| attack_tonic | booster |
| defense_tonic | booster |
| speed_tonic | booster |

## Battles and dungeons: placeholders (#262)

Battles (#258 to #261) ship with placeholders: the arena is a gradient drawn in code
(`ARENA` in `src/screens/BattleScreen.tsx`), creatures are the flat `CreatureArt`, a
guardian is the same species drawn bigger, and the world's dungeon entrances are plain
stone arches from the world map. Ticket #262 replaces them. Style: the same soft, round,
low-poly look as the chests and avatar; flat colours with a little gradient, no
realistic textures. Budgets are for phones.

| Asset | Count | Where it is used | Needs | Budget |
| --- | --- | --- | --- | --- |
| Dungeon entrance | 5: `mossy_burrow` (rooty burrow in a mossy hill), `tide_cave` (sea cave with shells and a tide pool), `ember_hollow` (glowing cracked rock arch), `sky_spire` (thin tower foot with floating stones), `night_garden` (hedge gate with lanterns) | world map, one per dungeon site | still model; a locked and an open look (e.g. lanterns or glow on); about 3 × 3 world units | 3k triangles, 300 KB |
| Battle arena | 5, one per dungeon, matching its entrance | background of the battle screen | still scene seen from one fixed camera, two standing spots (foe back right, you front left) | 8k triangles, 600 KB |
| Guardian look | 5: `mossling`, `saltwhale`, `hearthdrake`, `aurora_stag`, `hearthkeeper` as bosses | last floor of each dungeon | crown, armour or aura added to the creature model (attachment, not a new creature) | 1.5k triangles each |
| Creature battle clips | every species (21, see Creatures) | battle screen | on top of idle and hop: `Attack`, `Burst`, `Brace`, `Hit`, `Faint`, `Heart` | in the creature's GLB |
| Hit effects | strike, burst (fire, water, plant), heart move | battle screen | particle sprite sheets or small meshes, 0.5 s each | 128 KB each |
| Element and focus icons | fire, water, plant; focus pip | battle HUD | flat SVG is fine; listed only so the 3D style matches | — |

Until then the placeholders stay. When a model lands, delete its row here and change
the table at the top.

## The island and houses (#279)

Everything below is drawn from placeholder shapes in code today: nature in
`src/world/Props.tsx` (one instanced mesh per part), built things in
`src/world/Landmarks.tsx`, and furniture in `Shape` of `src/world/HouseScene.tsx`. Same
low-poly, flat-colour style as the avatar and chests. Sizes are metres; the avatar is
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

## Adding a model

Export a GLB next to the others, add it to the `require` list the app loads it from
(`src/chest3d/ChestScene.tsx` for chests, `src/avatar3d/models.ts` for clothing), and
draw it in `Reward` of `ChestScene.tsx` instead of the flat picture. Phones show
pictures rendered from the models until native 3D is measured on a device (#160).
