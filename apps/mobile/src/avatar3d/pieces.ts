// The rows of the clothes picker: one row per piece, each with its colours from
// light to dark.

import type { WardrobeItem } from '../features/avatar';
import { sortLightToDark } from './colorOrder';
import { AVATAR_ITEMS, pieceOf } from './items';

/** The items in rows by piece, in the order the pieces first appear. An item the app has no model for is left out. */
export function piecesOf(items: WardrobeItem[]): { piece: string; items: WardrobeItem[] }[] {
  const swatch = (item: WardrobeItem) => (AVATAR_ITEMS as Record<string, { swatch?: string }>)[item.key]?.swatch ?? '#808080';
  const pieces: { piece: string; items: WardrobeItem[] }[] = [];
  for (const item of items) {
    if (!(item.key in AVATAR_ITEMS)) continue;
    const piece = pieceOf(item.key);
    const row = pieces.find((p) => p.piece === piece);
    if (row) row.items.push(item);
    else pieces.push({ piece, items: [item] });
  }
  return pieces.map((p) => ({ piece: p.piece, items: sortLightToDark(p.items, swatch, (i) => i.key) }));
}
