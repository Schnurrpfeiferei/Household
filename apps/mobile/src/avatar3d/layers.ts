// What a phone stacks to show the avatar: pictures rendered ahead of time from the
// same models (scripts/render-avatar-sprites.mjs), back to front: the body, its underwear, shoes,
// bottoms, a top, hair, and a face in front of the hair. This file only picks the
// names; pictures.native.tsx draws them.

import manifest from '../../assets/avatar3d/export/manifest.json';
import { rgbOf } from './colorOrder';
import type { Look } from './figure';

const slug = (hex: string) => hex.replace('#', '').toLowerCase();

/** The option of `options` closest to `hex`, so that a colour a newer server offers still shows. */
export function nearestColor(hex: string, options: readonly string[]): string {
  const [r, g, b] = rgbOf(hex);
  let best = options[0];
  let bestDistance = Infinity;
  for (const option of options) {
    const [or, og, ob] = rgbOf(option);
    const distance = (r - or) ** 2 + (g - og) ** 2 + (b - ob) ** 2;
    if (distance < bestDistance) {
      best = option;
      bestDistance = distance;
    }
  }
  return best;
}

const itemOf = (id: string) => manifest.items.find((item) => item.id === id);

/** The names of the pictures of a look, back to front. An empty slot or an id the app does not know adds none. */
export function layersOf(look: Look): string[] {
  const skin = slug(nearestColor(look.skin, manifest.colors.skin.options));
  const hairColor = slug(nearestColor(look.hairColor, manifest.colors.hair.options));
  const underwear = slug(nearestColor(look.underwearColor, manifest.colors.underwear.options));
  const worn = (id: string, slot: string) => {
    const item = itemOf(id);
    return item?.slot === slot ? item : undefined;
  };
  const shoes = worn(look.shoes, 'shoes');
  const bottom = worn(look.bottom, 'bottom');
  const top = worn(look.top, 'top');
  const hair = worn(look.hair, 'hair');
  const face = worn(look.face, 'face');
  const names = [(shoes?.hides as string[] | undefined)?.includes('feet') ? `body:${skin}:nofeet` : `body:${skin}`, `underwear:${underwear}`];
  if (shoes) names.push(`item:${shoes.id}`);
  if (bottom) names.push(`item:${bottom.id}`);
  if (top) names.push(`item:${top.id}`);
  if (hair) names.push(`hair:${hair.id}:${hairColor}`);
  if (face) names.push(`face:${face.id}`);
  return names;
}
