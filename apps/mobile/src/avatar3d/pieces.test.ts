import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import type { WardrobeItem } from '../features/avatar';
import { lightness } from './colorOrder';
import { piecesOf } from './pieces';

const item = (key: string, slot: WardrobeItem['slot'], owned = false): WardrobeItem => ({ key, slot, rarity: 'common', season: null, default_unlocked: owned, owned, first_at_ms: null });
const all = manifest.items.filter((i) => i.slot === 'top' || i.slot === 'bottom' || i.slot === 'shoes').map((i) => item(i.id, i.slot as WardrobeItem['slot']));

describe('the rows of the clothes picker', () => {
  it('has one row per piece with its colours from light to dark, whatever order the server lists them in', () => {
    const tops = all.filter((i) => i.slot === 'top');
    for (const list of [tops, [...tops].reverse()]) {
      const rows = piecesOf(list);
      expect(rows.map((r) => r.piece).sort()).toEqual(['top_bunny_tshirt', 'top_hoodie', 'top_open_hoodie', 'top_plain_tshirt', 'top_striped_tshirt', 'top_tank', 'top_varsity_jacket']);
      for (const row of rows) {
        expect(row.items.length).toBe(4);
        const light = row.items.map((i) => lightness(manifest.items.find((m) => m.id === i.key)!.swatch!));
        for (let k = 1; k < light.length; k++) expect(light[k - 1], row.piece).toBeGreaterThanOrEqual(light[k] - 0.001);
      }
      // The tank top: white, then blue, red and black.
      expect(rows.find((r) => r.piece === 'top_tank')!.items.map((i) => i.key)).toEqual(['top_tank', 'top_tank_blue', 'top_tank_red', 'top_tank_black']);
    }
  });

  it('puts a colour a later server adds where its lightness says, and skips what the app cannot draw', () => {
    const rows = piecesOf([...all.filter((i) => i.key.startsWith('bottom_jeans')), item('bottom_future_thing', 'bottom')]);
    expect(rows.map((r) => r.piece)).toEqual(['bottom_jeans']);
    expect(rows[0].items.map((i) => i.key)).toEqual(['bottom_jeans_light', 'bottom_jeans_olive', 'bottom_jeans', 'bottom_jeans_black']);
  });
});
