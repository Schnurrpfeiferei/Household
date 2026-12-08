import { describe, expect, it } from 'vitest';

import manifest from '../../assets/avatar3d/export/manifest.json';
import { hue, lightness, rgbOf, sortLightToDark } from './colorOrder';

const same = (x: string) => x;

describe('the order of colours', () => {
  it('reads short and long hex values', () => {
    expect(rgbOf('#fff')).toEqual([255, 255, 255]);
    expect(rgbOf('#6FA8DC')).toEqual([111, 168, 220]);
    expect(rgbOf('nonsense')).toEqual([0, 0, 0]);
  });

  it('measures lightness from black to white and gives greys no hue', () => {
    expect(lightness('#000000')).toBe(0);
    expect(lightness('#FFFFFF')).toBeCloseTo(1, 5);
    expect(lightness('#808080')).toBeGreaterThan(lightness('#404040'));
    expect(hue('#808080')).toBe(0);
    expect(hue('#FF0000')).toBe(0);
    expect(hue('#00FF00')).toBe(120);
    expect(hue('#0000FF')).toBe(240);
  });

  it('puts light colours first, whatever order they came in', () => {
    const colors = ['#3A3A40', '#F0F0EC', '#D9574E', '#6FA8DC'];
    const sorted = sortLightToDark(colors, same, same);
    expect(sorted).toEqual(['#F0F0EC', '#6FA8DC', '#D9574E', '#3A3A40']);
    expect(sortLightToDark([...colors].reverse(), same, same)).toEqual(sorted);
    // A colour added later finds its place by its value, not at the end.
    expect(sortLightToDark([...colors, '#FFFFFF', '#101010'], same, same)).toEqual(['#FFFFFF', '#F0F0EC', '#6FA8DC', '#D9574E', '#3A3A40', '#101010']);
  });

  it('breaks ties by hue and then by id, the same every time', () => {
    const items = [
      { id: 'b', color: '#112233' },
      { id: 'a', color: '#112233' },
      { id: 'c', color: '#332211' },
    ];
    const order = (list: typeof items) => sortLightToDark(list, (i) => i.color, (i) => i.id).map((i) => i.id);
    // Equal lightness: the bluer hue (#112233) comes after the redder one (#332211) by hue, then a before b.
    const first = order(items);
    expect(order([...items].reverse())).toEqual(first);
    expect(first.indexOf('a')).toBeLessThan(first.indexOf('b'));
  });

  it('orders every picker of the manifest from light to dark', () => {
    const rows = [manifest.colors.skin.options, manifest.colors.hair.options];
    const pieces = new Map<string, string[]>();
    for (const item of manifest.items) {
      if (!item.swatch) continue;
      const piece = item.variantOf ?? item.id;
      pieces.set(piece, [...(pieces.get(piece) ?? []), item.swatch]);
    }
    for (const row of [...rows, ...pieces.values()]) {
      const sorted = sortLightToDark(row, same, same).map(lightness);
      for (let i = 1; i < sorted.length; i++) expect(sorted[i - 1]).toBeGreaterThanOrEqual(sorted[i] - 0.001);
    }
  });
});
