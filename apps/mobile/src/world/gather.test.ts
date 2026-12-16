import { describe, expect, it } from 'vitest';

import { WORLD_ITEMS } from '../features/pocket';
import { BITE_WINDOW, CATCHES, caught, digSpots, fishFor, fishingSpot, nearSpot, propSpots, waterNear } from './gather';
import { ISLAND, regionAt, wet } from './map';
import { island } from './scatter';

const map = ISLAND;
const spots = propSpots(map, island(map).props);

describe('gathering spots', () => {
  it('has every kind of spot on the island, each giving an item the server accepts for it', () => {
    const kinds = new Set(spots.map((s) => s.kind));
    for (const kind of ['fruit', 'flower', 'shell', 'wood', 'stone', 'mushroom'] as const) expect(kinds.has(kind)).toBe(true);
    for (const s of [...spots, ...digSpots(map, '2026-12-16')]) {
      expect(WORLD_ITEMS[s.kind]).toContain(s.item);
      expect(s.key.startsWith(`${s.kind}:`)).toBe(true);
    }
    expect(new Set(spots.map((s) => s.key)).size).toBe(spots.length);
  });

  it('puts wood in the forest, stone in the hills and shells on the beach', () => {
    for (const s of spots.filter((x) => x.kind === 'wood')) expect(regionAt(map, s.at)).toBe('whisperwood');
    for (const s of spots.filter((x) => x.kind === 'stone')) expect(regionAt(map, s.at)).toBe('copper_hills');
    for (const s of spots.filter((x) => x.kind === 'shell')) expect(regionAt(map, s.at)).toBe('sunfall_beach');
  });

  it('moves the dig spots every day, on dry land', () => {
    const today = digSpots(map, '2026-12-16');
    expect(today).toHaveLength(6);
    expect(digSpots(map, '2026-12-16')).toEqual(today);
    expect(digSpots(map, '2026-12-17')[0].at).not.toEqual(today[0].at);
    for (const s of today) expect(wet(map, s.at)).toBe(false);
  });

  it('finds the nearest spot not picked today', () => {
    const fruit = spots.find((s) => s.kind === 'fruit')!;
    expect(nearSpot(spots, fruit.at, new Set())?.key).toBe(fruit.key);
    expect(nearSpot(spots, fruit.at, new Set([fruit.key]))?.key).not.toBe(fruit.key);
  });
});

describe('fishing', () => {
  it('fishes the sea from the end of the pier, the river from its bank and the pond from its edge', () => {
    const { pier } = map;
    expect(waterNear(map, { x: pier.at.x, z: pier.at.z + pier.length / 2 - 0.5 })).toBe('sea');
    const bank = { x: map.river.path[3].x - map.river.width / 2 - 1, z: map.river.path[3].z };
    expect(waterNear(map, bank)).toBe('river');
    const pond = map.ponds[0];
    expect(waterNear(map, { x: pond.at.x + pond.radius + 1, z: pond.at.z })).toBe('pond');
    expect(waterNear(map, map.start)).toBeNull();
  });

  it('gives a few catches per water a day', () => {
    const used = new Set<string>();
    for (let n = 0; n < CATCHES; n++) {
      const key = fishingSpot('river', used)!;
      expect(key).toBe(`fish:river:${n}`);
      used.add(key);
    }
    expect(fishingSpot('river', used)).toBeNull();
    expect(fishingSpot('sea', used)).toBe('fish:sea:0');
  });

  it('has fish of the place, and rare ones only at night', () => {
    expect(['minnow', 'carp', 'koi']).toContain(fishFor('pond', 12, 0.5));
    const seaByDay = new Set(Array.from({ length: 50 }, (_, i) => fishFor('sea', 12, i / 50)));
    const seaByNight = new Set(Array.from({ length: 50 }, (_, i) => fishFor('sea', 23, i / 50)));
    expect(seaByDay.has('moonfish')).toBe(false);
    expect(seaByNight.has('moonfish')).toBe(true);
    for (const fish of [...seaByDay, ...seaByNight]) expect(WORLD_ITEMS.fish).toContain(fish);
  });

  it('catches only within the bite', () => {
    expect(caught(9, 10)).toBe('early');
    expect(caught(10.2, 10)).toBe('caught');
    expect(caught(10 + BITE_WINDOW + 0.01, 10)).toBe('late');
  });
});
