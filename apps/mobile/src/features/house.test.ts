import { describe, expect, it } from 'vitest';

import { fits, footprint, missing, pieceAt, place, spare, type CatalogPiece } from './house';

const catalog: CatalogPiece[] = [
  { key: 'bed_single', width: 2, depth: 3, rug: false, recipe: [{ item: 'wood', count: 3 }] },
  { key: 'chair', width: 1, depth: 1, rug: false, recipe: [{ item: 'wood', count: 2 }] },
  { key: 'table_round', width: 2, depth: 2, rug: false, recipe: [{ item: 'wood', count: 3 }] },
  { key: 'rug_round', width: 3, depth: 3, rug: true, recipe: [{ item: 'flower_pink', count: 2 }] },
];
const at = (piece: string, x: number, z: number, turn = 0) => ({ piece, x, z, turn });

describe('house rules', () => {
  it('keeps pieces in the room, turned or not', () => {
    expect(footprint(catalog, 8, at('bed_single', 6, 5))).toHaveLength(6);
    expect(footprint(catalog, 8, at('bed_single', 7, 5))).toBeNull();
    expect(footprint(catalog, 8, at('bed_single', 5, 6, 1))).toHaveLength(6);
    expect(footprint(catalog, 8, at('throne', 0, 0))).toBeNull();
  });

  it('lets pieces stand on a rug but not on each other', () => {
    expect(fits(catalog, 8, [at('rug_round', 0, 0), at('table_round', 0, 0)])).toBe(true);
    expect(fits(catalog, 8, [at('table_round', 0, 0), at('chair', 1, 1)])).toBe(false);
  });

  it('finds the piece on a tile, furniture before the rug under it', () => {
    const pieces = [at('rug_round', 0, 0), at('table_round', 0, 0)];
    expect(pieceAt(catalog, 8, pieces, 1, 1)).toBe(1);
    expect(pieceAt(catalog, 8, pieces, 2, 2)).toBe(0);
    expect(pieceAt(catalog, 8, pieces, 5, 5)).toBe(-1);
  });

  it('places a piece, pulled back into the room at the edge, and refuses a taken tile', () => {
    expect(place(catalog, 8, [], at('bed_single', 7, 7))?.[0]).toEqual(at('bed_single', 6, 5));
    expect(place(catalog, 8, [at('chair', 0, 0)], at('chair', 0, 0))).toBeNull();
  });

  it('counts what is owned but not placed, and what crafting lacks', () => {
    expect(spare({ owned: [{ piece: 'chair', count: 2 }] }, [at('chair', 0, 0)])).toEqual({ chair: 1 });
    expect(missing(catalog[1], [{ item: 'wood', count: 1 }])).toEqual([{ item: 'wood', count: 1 }]);
    expect(missing(catalog[1], [{ item: 'wood', count: 5 }])).toEqual([]);
  });
});
