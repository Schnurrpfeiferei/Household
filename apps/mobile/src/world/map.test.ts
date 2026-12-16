import { describe, expect, it } from 'vitest';

import { ISLAND, decks, doorstep, groundAt, inland, nearPlace, onDeck, regionAt, standAt, toLine, wet } from './map';
import { BODY, Obstacles, island, random, scatter, slide, walkable } from './scatter';

const map = ISLAND;
const { props, solid } = island(map);

describe('the island', () => {
  it('is large', () => {
    let minX = 0;
    let maxX = 0;
    let minZ = 0;
    let maxZ = 0;
    for (let x = -150; x <= 150; x += 2) {
      for (let z = -130; z <= 130; z += 2) {
        if (inland(map, { x, z }) <= 0) continue;
        minX = Math.min(minX, x);
        maxX = Math.max(maxX, x);
        minZ = Math.min(minZ, z);
        maxZ = Math.max(maxZ, z);
      }
    }
    expect(maxX - minX).toBeGreaterThanOrEqual(150);
    expect(maxZ - minZ).toBeGreaterThanOrEqual(150);
  });

  it('has at least eight named regions, each found at its own heart', () => {
    expect(new Set(map.regions.map((r) => r.key)).size).toBeGreaterThanOrEqual(8);
    for (const r of map.regions) expect(regionAt(map, r.at)).toBe(r.key);
  });

  it('is sea far out and land in the middle', () => {
    expect(wet(map, { x: 0, z: 140 })).toBe(true);
    expect(wet(map, map.start)).toBe(false);
    expect(groundAt(map, { x: 0, z: 140 })).toBeLessThan(groundAt(map, map.start));
  });

  it('cuts the river below the water, with bridges across it', () => {
    const mid = map.river.path[3];
    expect(wet(map, mid)).toBe(true);
    for (const b of map.bridges) {
      expect(toLine(b.at, map.river.path)).toBeLessThan(map.river.width / 2);
      // Both ends land on dry ground.
      for (const end of [-1, 1]) {
        const at = { x: b.at.x + Math.sin(b.turn) * end * (b.length / 2 + 0.6), z: b.at.z + Math.cos(b.turn) * end * (b.length / 2 + 0.6) };
        expect(wet(map, at)).toBe(false);
      }
    }
  });

  it('runs the pier from the beach out over the sea', () => {
    const { pier } = map;
    expect(inland(map, { x: pier.at.x, z: pier.at.z - pier.length / 2 })).toBeGreaterThan(0);
    expect(inland(map, { x: pier.at.x, z: pier.at.z + pier.length / 2 })).toBeLessThan(0);
    expect(standAt(map, pier.at)).toBeGreaterThan(groundAt(map, pier.at));
  });

  it('puts five dungeon gates on land, each in its region, with a walkable doorstep', () => {
    expect(map.dungeons.map((g) => g.key).sort()).toEqual(['ember_hollow', 'mossy_burrow', 'night_garden', 'sky_spire', 'tide_cave']);
    for (const g of map.dungeons) {
      expect(regionAt(map, g.at)).toBe(g.region);
      expect(walkable(map, solid, doorstep(g.at, g.turn, 2.2))).toBe(true);
    }
  });
});

describe('scatter', () => {
  it('is the same every time for the same seed', () => {
    expect(scatter(map).slice(0, 50)).toEqual(props.slice(0, 50));
    expect(random(1)()).toBe(random(1)());
  });

  it('grows hundreds of things, all on dry land', () => {
    expect(props.length).toBeGreaterThan(500);
    for (const p of props) expect(wet(map, p.at)).toBe(false);
  });

  it('keeps paths, plots and the start clear of trees', () => {
    const trees = props.filter((p) => ['pine', 'oak', 'fruit_tree', 'palm', 'boulder'].includes(p.kind));
    for (const t of trees) {
      for (const path of map.paths) expect(toLine(t.at, path)).toBeGreaterThan(2);
      for (const plot of map.plots) expect(Math.hypot(t.at.x - plot.at.x, t.at.z - plot.at.z)).toBeGreaterThan(6);
    }
    expect(walkable(map, solid, map.start)).toBe(true);
  });

  it('grows fruit trees in the orchard and pines in the forest', () => {
    expect(props.filter((p) => p.kind === 'fruit_tree' && regionAt(map, p.at) === 'orchard').length).toBeGreaterThan(10);
    expect(props.filter((p) => p.kind === 'pine' && regionAt(map, p.at) === 'whisperwood').length).toBeGreaterThan(50);
  });
});

describe('walking', () => {
  it('does not walk into the sea, the river or a tree', () => {
    expect(walkable(map, solid, { x: 0, z: 140 })).toBe(false);
    expect(walkable(map, solid, map.river.path[3])).toBe(false);
    const tree = props.find((p) => p.kind === 'pine')!;
    expect(walkable(map, solid, tree.at)).toBe(false);
    expect(solid.hits({ x: tree.at.x + 0.55 * tree.scale + BODY - 0.05, z: tree.at.z }, BODY)).toBe(true);
  });

  it('does not walk into a house', () => {
    const home = map.plots[0];
    expect(walkable(map, solid, home.at)).toBe(false);
  });

  it('crosses the river on a bridge', () => {
    for (const b of map.bridges) {
      expect(onDeck(b, b.at)).toBe(true);
      expect(walkable(map, solid, b.at)).toBe(true);
    }
    expect(decks(map)).toHaveLength(map.bridges.length + 1);
  });

  it('glides around an obstacle instead of stopping', () => {
    const rock = new Obstacles([{ at: { x: 0, z: 4 }, radius: 1 }]);
    // Walking straight at the rock, a little off centre, the avatar goes round it and comes out the other side.
    let at = { x: 0.05, z: 1 };
    for (let i = 0; i < 200; i++) {
      at = slide(map, rock, at, { x: at.x, z: at.z + 0.05 });
      expect(rock.hits(at, BODY)).toBe(false);
    }
    expect(at.z).toBeGreaterThan(6);
  });
});

describe('things in reach', () => {
  it('finds a chest only when there is one', () => {
    expect(nearPlace(map, map.chest, true)?.key).toBe('chest');
    expect(nearPlace(map, map.chest, false)?.key).not.toBe('chest');
  });

  it('finds a dungeon gate from its doorstep', () => {
    const gate = map.dungeons[0];
    const place = nearPlace(map, doorstep(gate.at, gate.turn, 2.2));
    expect(place).toEqual({ key: 'dungeon', at: gate.at, dungeon: gate.key });
  });

  it('finds your own front door', () => {
    const home = map.plots[0];
    expect(nearPlace(map, doorstep(home.at, home.turn, 2.8))?.key).toBe('home');
    expect(nearPlace(map, map.start)).toBeNull();
  });
});
