# The avatar

Status: in the app. A modular 3D chibi figure made in Blender (#120) is the avatar of
every person (#127 to #131): the server owns what is unlocked and worn, the editor under
Home, "Avatar" changes it, and every place that shows a person's avatar draws it. On the
web the figure is live; on iOS and Android it is pictures rendered from the same models
(decisions 174 to 178 in [DECISIONS.md](../DECISIONS.md)). The flat figure of decisions 164
to 168 is gone.

## Where the files are

| Path | What |
| --- | --- |
| `apps/mobile/assets/avatar3d/avatar3d.blend` | Working file (made with Blender 5.3). The `source_imports` collection keeps the untouched imported parts. |
| `apps/mobile/assets/avatar3d/export/*.glb` | One file per item, plus the base body and the animations. |
| `apps/mobile/assets/avatar3d/export/manifest.json` | Items, slots, colours and animations. The editor reads this. |
| `apps/mobile/assets/avatar3d/parts/*.fbx` | The raw clothing models, as delivered. |
| `apps/mobile/assets/avatar3d/reference/*.png` | Generated pictures of the body, hair and clothes, kept as visual reference. |
| `apps/mobile/assets/avatar3d/faces/*.png` | The face drawings (512 by 512, transparent). |
| `apps/mobile/assets/avatar3d/textures/*.png` | The clothing textures (1024 by 1024). The first colour of each item is also embedded in its GLB. |
| `apps/mobile/assets/avatar3d/sprites/*.png` | The pictures a phone stacks (made by `apps/mobile/scripts/render-avatar-sprites.mjs`, do not edit by hand). |
| `apps/mobile/assets/chest/*.glb`, `sprites/*.png` | The three chest models (creature, cloth, utility) with their `Open` clip; `scripts/render-chest-sprites.mjs` draws each chest, silver and golden being the creature chest with a recoloured rail, at 8 points of the opening, and `ChestArt` shows the frame its `lid` asks for. Run the script again after a chest model changes. |
| `apps/mobile/assets/avatar3d/paint_textures.py` | Paints those textures; run it inside Blender. |

## How it is put together

One base body and one item per slot, all bound to the same skeleton.

| Slot | Items |
| --- | --- |
| Base | `body_base.glb` (body and blank head) |
| Face | `face_friendly` friendly, `face_laughing` laughing, `face_curious` curious, `face_sleepy` sleepy, `face_cheeky` cheeky, `face_determined` determined |
| Hair | `hair_braids` braids, `hair_short` short, `hair_buns` space buns, `hair_spiky` spiky |
| Top | `top_tank` tank top, `top_bunny_tshirt` bunny T-shirt, `top_hoodie` hoodie, `top_open_hoodie` open hoodie, `top_plain_tshirt` plain T-shirt, `top_striped_tshirt` striped T-shirt, `top_varsity_jacket` varsity jacket |
| Bottom | `bottom_briefs` briefs, `bottom_jeans` jeans, `bottom_cargo` cargo trousers, `bottom_overalls` overalls, `bottom_skirt` pleated skirt |
| Shoes | `shoes_baby` baby shoes, `shoes_sneakers` sneakers (optional: the figure can be barefoot) |

Each clothing item also has three further colours (see Colours). There are no hats or
glasses yet.

- Every GLB carries its own copy of the skeleton (`chibi_rig`, 20 bones). To combine
  items, bind them all to one skeleton by bone name.
- Bones: `root`, `hips`, `spine`, `chest`, `neck`, `head`, and for `.L` and `.R`:
  `shoulder`, `upper_arm`, `forearm`, `hand`, `thigh`, `shin`, `foot`.
- The figure is about 1.7 units tall and stands on the origin. In the GLBs Y is up
  and the figure looks along +Z.
- Faces and hair move rigidly with the `head` bone, each shoe with its `foot` bone.
  Other clothes take their weights from the body.
- On a top with sleeves, the weights fade smoothly from the sleeve into the body of the
  garment along the cloth itself. Taking them from the nearest skin instead pulls a flap
  out under a raised arm. A thin cloth layer under each shoulder moves like the skin.

## Colours

Skin, hair and underwear are plain materials with no image textures. The editor sets the
base colour of the material by its name: `skin`, `hair`, `underwear` or `cloth`. The options
and defaults are in `manifest.json` under `colors` (6 skin tones, 9 hair colours, 10 underwear
colours). The three are free and stored per person on the server (`avatars.skin`, `hair_color`,
`underwear_color`).

Every piece of clothing comes in four colours, 36 items from 9 models. In the manifest
the further colours name their first one in `variantOf` and share its GLB, and `swatch`
is the colour to show in a picker.

- The tank top, the plain T-shirt and the briefs use the plain `cloth` material: the editor sets its
  colour to the item's `swatch`.
- Every other piece has a material named after the item. Its first colour is inside the
  GLB; a further colour names a `texture` that replaces it.

A face is a thin mesh just above the front of the head with a transparent texture, so
it works on every skin tone. Its GLB uses alpha blending.

## Body zones

`body_base.glb` holds six meshes: `body_base`, `head_base`, `body_underwear`, `body_torso`,
`body_hips` and `body_feet`. The last three are the skin under the top, the briefs and
the shoes, split off so that an item can hide them through `hides` in the manifest.
Only `shoes_baby` hides a zone (`feet`): the foot is bigger than that shoe, and the leg
ends inside its sock. The torso and hips stay visible under clothes: with them hidden,
you could see into the figure through the arm and leg openings.

`body_underwear` is a plain white vest and briefs (the shapes of the tank top and the briefs, pulled
to 2.5 mm over the skin) with its own `underwear` material. It is always drawn, whatever the
figure wears, so an open jacket or a skirt never shows bare skin. It is under every garment, which
lies 8 mm out. It is listed under `alwaysVisible` in the manifest and no item can hide it. Its colour is
chosen in the editor like the hair's, so a phone draws it as a layer of its own
(`underwear:<hex>`, over the body and under the clothes).

## Animations

`anim_wave.glb` holds only the skeleton and the clip `wave`: 2 seconds (48 frames at
24 per second), a right-hand wave with a shoulder lift and a slight lean of the upper body (so the top moves), starting and ending in the rest pose. Play it on the
shared skeleton.

## Adding an item

1. In `avatar3d.blend`, fit the mesh to the body in the rest pose.
2. Name it by slot and what it is, such as `top_hoodie`; a further colour adds the
   colour, such as `top_hoodie_red`. Add each id to the `AvatarItem` enum in
   `apps/mobile/src/avatar3d/items.ts` and in the server's `wardrobe` in `apps/server/src/quests.rs` (a test fails when the manifest and the server differ), with its rarity and whether it is unlocked from the start.
3. Bind it to `chibi_rig`: hair and faces fully to `head`, clothes with weights
   transferred from the body.
4. Give it the material of its kind (`skin`, `hair` or `cloth`), or its own textured
   material named after the item.
5. Export the item with the skeleton, without animations, to `export/<id>.glb`.
6. Add it to `manifest.json`, and name its file in `apps/mobile/src/avatar3d/models.ts`, add its names to the five locale files (`avatar3d-<slot>-<piece>`, a new colour word `avatar3d-colour-<name>`), and render the phone pictures again (`node apps/mobile/scripts/render-avatar-sprites.mjs`).

## Wardrobe and unlock rules

- Slots: `hair`, `top`, `bottom`, `shoes`. Faces are in the models for later animations
  and situations, but nobody chooses, unlocks or finds one.
- Every colour of a piece is its own item. Free from the start: every colour of the plain
  T-shirt (`top_plain_tshirt*`), the jeans (`bottom_jeans*`) and the sneakers
  (`shoes_sneakers*`), and every hair style. Everything else is unlocked one item at a time
  by a clothing chest.
- Skin, hair and underwear colour are always free: any colour of the manifest's options.
- Hair, top and bottom are always worn; shoes may come off.
- A new person wears the white plain T-shirt, jeans, sneakers and short hair, skin
  `#F4C7A4` and hair `#7A4E32`.
- Colour rows and swatch rows are sorted from light to dark by `sortLightToDark`.

## Open

- Live 3D on a phone (`@react-three/fiber/native` with `expo-gl`) is untried; phones show
  stacked pictures (decision 178). Nothing was run on a device.
- The parts came without textures. The ones in `textures/` were painted by script from
  the mesh, with colours taken from the source file names where they named one.
- The part named "denim shorts" is modelled down to the ankle, so it is listed as jeans.
- No hats or glasses: the flat avatar's head and face slots have no 3D counterpart.
- Small roughness in the meshes: a crease at the back of the tank top and at the front
  of the briefs, and a visible edge where the hair was filled in.
- Pictures for phones are stacked from the front only; a layer that reaches in front of
  another one (a braid over a top) always follows the same order: body, shoes, bottoms,
  top, hair, face.
