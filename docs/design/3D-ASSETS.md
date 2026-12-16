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
| Creatures | none | all 21 species |
| Boost items | none | all 9 items |
| Battles and dungeons (#262) | none (placeholders) | 5 entrances, 5 arenas, 5 guardian looks, 5 hit effects, creature battle clips |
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

## Creatures: all missing

Creatures are drawn in code from their key (`CreatureArt`, `creatureLook` in
`features/quests.ts`). None has a 3D model. Each needs a small rigged model with at
least an idle and a hop (the world's companion uses the same), ideally a "reveal" pose
for the chest. Rarity and element from the server's catalog (`apps/server/src/quests.rs`):

| Species | Rarity | Element |
| --- | --- | --- |
| mossling | common | plant |
| puddlefin | common | water |
| crumbbug | common | plant |
| dustbunny | common | plant |
| sprouty | common | plant |
| pebblet | common | plant |
| drizzlet | common | water |
| wickling | common | fire |
| kettlefox | rare | fire |
| ladlepup | rare | water |
| breadwing | rare | plant |
| thimbleowl | rare | plant |
| pantrycat | rare | fire |
| saltwhale | rare | water |
| hearthdrake | epic | fire |
| cinderkit | epic | fire |
| tidelantern | epic | water |
| gildedstag | epic | plant |
| ember_wyrm | legendary | fire |
| aurora_stag | legendary | water |
| hearthkeeper | legendary | fire |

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

## Adding a model

Export a GLB next to the others, add it to the `require` list the app loads it from
(`src/chest3d/ChestScene.tsx` for chests, `src/avatar3d/models.ts` for clothing), and
draw it in `Reward` of `ChestScene.tsx` instead of the flat picture. Phones show
pictures rendered from the models until native 3D is measured on a device (#160).
