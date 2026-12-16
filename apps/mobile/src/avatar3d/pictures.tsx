// Still pictures of the avatar for every small view: lists, headers, cards and
// the reveal of a chest. They are drawn once per look (see studio.ts) and cached,
// so a screen with five avatars holds five images, not five canvases. On a phone
// the same components compose pictures that were rendered ahead of time
// (pictures.native.tsx).

import { Image, View } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { manifest } from './figure';
import { lookOf } from './look';
import { usePicture } from './studio';

/** The width and height of a picture of the whole figure at `size` wide. */
export const figureSize = (size: number) => ({ width: size, height: Math.round(size * 1.4) });

/** The whole figure, standing still. `size` is the width. */
export function AvatarPicture({ look = DEFAULT_LOOK, worn = STARTER_WORN, size = 120, label, face }: { look?: AvatarLook; worn?: Worn[]; size?: number; label?: string; /** A face other than the friendly one, for a character in a situation. */ face?: string }) {
  const shown = lookOf(look, worn, face);
  const box = figureSize(size);
  const uri = usePicture(`figure:${box.width}:${JSON.stringify(shown)}`, (s) => s.figure(shown, box.width * 2, box.height * 2));
  return (
    <View style={box} accessible={!!label} accessibilityLabel={label} accessibilityRole={label ? 'image' : undefined}>
      {uri ? <Image source={{ uri }} style={box} /> : null}
    </View>
  );
}

const itemOf = (id: string) => manifest.items.find((item) => item.id === id);

/** One item on its own, as on its tile. An id the app does not know has no picture. */
export function ItemPicture({ item, size = 60 }: { item: string; size?: number }) {
  const def = itemOf(item);
  const uri = usePicture(`item:${item}`, (s) => (def ? s.clothing(def) : ''));
  return uri ? <Image source={{ uri }} style={{ width: size, height: size }} /> : <View style={{ width: size, height: size }} />;
}

/** A hair style on a head in the chosen colours. */
export function HairPicture({ item, hairColor, skin, size = 60 }: { item: string; hairColor: string; skin: string; size?: number }) {
  const def = itemOf(item);
  const face = manifest.items.find((one) => one.slot === 'face');
  const uri = usePicture(`hair:${item}:${hairColor}:${skin}`, (s) => (def && face ? s.hair(def, hairColor, skin, face) : ''));
  return uri ? <Image source={{ uri }} style={{ width: size, height: size }} /> : <View style={{ width: size, height: size }} />;
}
