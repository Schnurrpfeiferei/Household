// The avatar on a phone: the same pictures as pictures.tsx, but not drawn live.
// React Native has no WebGL in this app yet (decision 175), so a figure is the
// pictures that scripts/render-avatar-sprites.mjs made from the same models,
// stacked (layers.ts). Cheap enough for a list with an avatar on every row.

import { Image, View } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { layersOf } from './layers';
import { lookOf } from './look';
import { SPRITES, SPRITE_SIZE } from './sprites.generated';

/** The width and height of a picture of the whole figure at `size` wide. */
export const figureSize = (size: number) => ({ width: size, height: Math.round((size * SPRITE_SIZE.height) / SPRITE_SIZE.width) });

function Stack({ names, width, height }: { names: string[]; width: number; height: number }) {
  return (
    <>
      {names.map((name) =>
        SPRITES[name] ? <Image key={name} source={SPRITES[name]} style={{ position: 'absolute', left: 0, top: 0, width, height }} /> : null,
      )}
    </>
  );
}

/** The whole figure, standing still. `size` is the width. */
export function AvatarPicture({ look = DEFAULT_LOOK, worn = STARTER_WORN, size = 120, label, face }: { look?: AvatarLook; worn?: Worn[]; size?: number; label?: string; /** A face other than the friendly one, for a character in a situation. */ face?: string }) {
  const box = figureSize(size);
  return (
    <View style={box} accessible={!!label} accessibilityLabel={label} accessibilityRole={label ? 'image' : undefined}>
      <Stack names={layersOf(lookOf(look, worn, face))} {...box} />
    </View>
  );
}

/** One item on its own, as on its tile. An id the app does not know has no picture. */
export function ItemPicture({ item, size = 60 }: { item: string; size?: number }) {
  const picture = SPRITES[`tile:${item}`];
  return picture ? <Image source={picture} style={{ width: size, height: size }} /> : <View style={{ width: size, height: size }} />;
}

// The head in a picture of the figure: where it sits, as a part of the whole picture.
const HEAD = { left: 70, top: 30, side: 220 } as const;

/** A hair style on a head in the chosen colours: the top of the figure, enlarged. */
export function HairPicture({ item, hairColor, skin, size = 60 }: { item: string; hairColor: string; skin: string; size?: number }) {
  const scale = size / HEAD.side;
  const whole = { width: SPRITE_SIZE.width * scale, height: SPRITE_SIZE.height * scale };
  const names = layersOf({ ...lookOf({ ...DEFAULT_LOOK, skin, hair_color: hairColor }, []), hair: item }).filter((name) => !name.startsWith('item:'));
  return (
    <View style={{ width: size, height: size, overflow: 'hidden' }}>
      <View style={{ position: 'absolute', left: -HEAD.left * scale, top: -HEAD.top * scale, ...whole }}>
        <Stack names={names} {...whole} />
      </View>
    </View>
  );
}
