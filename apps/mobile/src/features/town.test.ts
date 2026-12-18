import { describe, expect, it } from 'vitest';

import { ISLAND } from '../world/map';
import { canPlace, pieceNear, snap, townSize, TOWN_SIZES, type TownPiece } from './town';

const map = ISLAND;
const bench = (x: number, z: number): TownPiece => ({ piece: 'bench', x, z, turn: 0 });

describe('town rules', () => {
  it('places on open grass in the village', () => {
    expect(canPlace(map, [], 'bench', { x: 0, z: 9 })).toBe(true);
  });

  it('keeps off the water, the houses, their doors, the fountain and the gates', () => {
    expect(canPlace(map, [], 'bench', map.river.path[3])).toBe(false);
    expect(canPlace(map, [], 'bench', { x: 0, z: 70 })).toBe(false);
    expect(canPlace(map, [], 'bench', map.plots[0].at)).toBe(false);
    expect(canPlace(map, [], 'bench', { x: map.plots[0].at.x, z: map.plots[0].at.z + 3.8 })).toBe(false);
    expect(canPlace(map, [], 'bench', map.plaza.at)).toBe(false);
    expect(canPlace(map, [], 'bench', map.dungeons[0].at)).toBe(false);
    expect(canPlace(map, [], 'bench', map.bridges[0].at)).toBe(false);
  });

  it('keeps pieces apart, a house further than a bench', () => {
    expect(canPlace(map, [bench(0, 9)], 'bench', { x: 0.4, z: 9 })).toBe(false);
    expect(canPlace(map, [bench(0, 9)], 'bench', { x: 1.5, z: 9 })).toBe(true);
    expect(canPlace(map, [bench(0, 12)], 'house_bakery', { x: 2, z: 12 })).toBe(false);
  });

  it('finds the piece a tap hits', () => {
    const pieces = [bench(0, 9), bench(4, 9)];
    expect(pieceNear(pieces, { x: 3.8, z: 9.2 })).toBe(1);
    expect(pieceNear(pieces, { x: 2, z: 13 })).toBe(-1);
  });

  it('snaps to a quarter metre and knows every catalog piece', () => {
    expect(snap({ x: 1.13, z: -2.6 })).toEqual({ x: 1.25, z: -2.5 });
    expect(townSize('house_windmill').height).toBeGreaterThan(4);
    expect(townSize('castle')).toEqual({ height: 1, width: 1, radius: 0.4 });
    expect(Object.keys(TOWN_SIZES)).toHaveLength(37);
  });
});
