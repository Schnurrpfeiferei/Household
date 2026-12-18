// What grows and lies around the island (#254): trees, rocks, flowers and more, scattered from the map's seed so every
// device sees the same island, and the obstacles the avatar walks around. Plain numbers, tested without a screen.
import { ISLAND, decks, groundAt, houseRadius, inland, onDeck, regionAt, toLine, wet, type RegionKey, type WorldMap } from './map';
import type { Vec } from './motion';

export type PropKind = 'pine' | 'oak' | 'fruit_tree' | 'palm' | 'rock' | 'boulder' | 'bush' | 'flower' | 'mushroom' | 'reed' | 'shell';

export interface Prop {
  kind: PropKind;
  at: Vec;
  /** Height of the ground under it. */
  y: number;
  scale: number;
  turn: number;
  /** Picks a colour from the kind's palette (flowers, fruit). */
  tint: number;
}

/** How wide each kind is to walk around, in metres at scale 1; 0 can be walked through. */
export const BLOCKS: Record<PropKind, number> = {
  pine: 0.55,
  oak: 0.65,
  fruit_tree: 0.55,
  palm: 0.4,
  rock: 0.6,
  boulder: 1.4,
  bush: 0.5,
  flower: 0,
  mushroom: 0,
  reed: 0,
  shell: 0,
};

/** A small, fast, seeded random source (mulberry32). */
export function random(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** For each region, the chance per 2.4-metre cell that a kind grows there. */
const GROWTH: Record<RegionKey, Partial<Record<PropKind, number>>> = {
  village: { oak: 0.06, bush: 0.08, flower: 0.2, rock: 0.02 },
  whisperwood: { pine: 0.42, oak: 0.22, bush: 0.14, mushroom: 0.1, rock: 0.04 },
  bloom_meadow: { flower: 0.8, bush: 0.08, oak: 0.04 },
  orchard: { flower: 0.2, bush: 0.08, oak: 0.04 },
  copper_hills: { rock: 0.2, boulder: 0.06, pine: 0.1, bush: 0.08, flower: 0.06 },
  highland: { pine: 0.28, rock: 0.1, flower: 0.18, bush: 0.08 },
  lantern_grove: { oak: 0.22, mushroom: 0.38, flower: 0.08, bush: 0.06 },
  sunfall_beach: { palm: 0.08, rock: 0.03, shell: 0.1 },
  mistbrook: { oak: 0.12, bush: 0.12, flower: 0.18 },
};

const CELL = 2.4;
const TREES: PropKind[] = ['pine', 'oak', 'fruit_tree', 'palm', 'boulder'];

/** Whether a prop of `kind` may stand at `at`: on dry land, off the paths and clear of the map's landmarks. */
function free(map: WorldMap, kind: PropKind, at: Vec): boolean {
  if (wet(map, at)) return false;
  const big = TREES.includes(kind) || kind === 'rock' || kind === 'bush';
  const near = (p: Vec, r: number) => Math.hypot(p.x - at.x, p.z - at.z) < r;
  const water = Math.min(toLine(at, map.river.path) - map.river.width / 2, ...map.ponds.map((p) => Math.hypot(at.x - p.at.x, at.z - p.at.z) - p.radius));
  if (kind === 'reed') return water > 0.2 && water < 2.2;
  if (kind === 'shell' && (inland(map, at) < 1.5 || inland(map, at) > 8)) return false;
  if (water < (big ? 2.5 : 0.8)) return false;
  if (inland(map, at) < (kind === 'palm' ? 3 : big ? 9 : kind === 'shell' ? 1.5 : 2)) return false;
  if (map.paths.some((p) => toLine(at, p) < (big ? 2.4 : 1.2))) return false;
  if (near(map.plaza.at, map.plaza.radius + (big ? 8 : 1))) return false;
  if (map.plots.some((p) => near(p.at, big ? 7 : 4))) return false;
  if (map.dungeons.some((g) => near(g.at, 5))) return false;
  if (decks(map).some((d) => onDeck(d, at, 4))) return false;
  return !near(map.start, 4) && !near(map.chest, 3);
}

/** The orchard's fruit trees: rows around the orchard's heart. */
function orchard(map: WorldMap, rand: () => number): Prop[] {
  const heart = map.regions.find((r) => r.key === 'orchard')!.at;
  const out: Prop[] = [];
  for (let i = -3; i <= 3; i++) {
    for (let j = -3; j <= 3; j++) {
      const at = { x: heart.x + i * 4.6 + (j % 2) * 2.3, z: heart.z + j * 4.2 };
      if (Math.hypot(i, j) > 3.6 || !free(map, 'fruit_tree', at)) continue;
      out.push({ kind: 'fruit_tree', at, y: groundAt(map, at), scale: 0.9 + rand() * 0.2, turn: rand() * Math.PI * 2, tint: Math.floor(rand() * 3) });
    }
  }
  return out;
}

/** Everything that grows on the island, the same on every device for the same map. */
export function scatter(map: WorldMap): Prop[] {
  const rand = random(map.seed);
  const out: Prop[] = orchard(map, rand);
  for (let x = -map.half.x * 1.15; x <= map.half.x * 1.15; x += CELL) {
    for (let z = -map.half.z * 1.15; z <= map.half.z * 1.15; z += CELL) {
      // Every cell draws the same number of times, so a change in one region leaves the rest of the island alone.
      const roll = rand();
      const jx = rand();
      const jz = rand();
      const extra = rand();
      const at = { x: x + jx * CELL, z: z + jz * CELL };
      if (inland(map, at) < 0) continue;
      const growth = GROWTH[regionAt(map, at)];
      let acc = 0;
      for (const [kind, chance] of Object.entries(growth) as [PropKind, number][]) {
        acc += chance;
        if (roll >= acc) continue;
        if (free(map, kind, at)) {
          const scale = kind === 'flower' || kind === 'mushroom' || kind === 'shell' ? 0.8 + extra * 0.5 : 0.8 + extra * 0.6;
          out.push({ kind, at, y: groundAt(map, at), scale, turn: extra * Math.PI * 2, tint: Math.floor(extra * 97) % 5 });
        }
        break;
      }
      // Reeds line the river and ponds wherever there is room.
      if (extra < 0.35 && free(map, 'reed', at)) out.push({ kind: 'reed', at, y: groundAt(map, at), scale: 0.8 + roll * 0.5, turn: jx * 6, tint: 0 });
    }
  }
  return out;
}

/** A round thing in the way. */
export interface Obstacle {
  at: Vec;
  radius: number;
}

/** Obstacles in a grid of buckets, so a step only checks the few nearby. */
export class Obstacles {
  private readonly cells = new Map<string, Obstacle[]>();
  constructor(
    list: Obstacle[],
    private readonly size = 4,
  ) {
    for (const o of list) {
      const r = Math.ceil(o.radius / size);
      const cx = Math.floor(o.at.x / size);
      const cz = Math.floor(o.at.z / size);
      for (let i = cx - r; i <= cx + r; i++) {
        for (let j = cz - r; j <= cz + r; j++) {
          const key = `${i},${j}`;
          const bucket = this.cells.get(key);
          if (bucket) bucket.push(o);
          else this.cells.set(key, [o]);
        }
      }
    }
  }

  private near(at: Vec): Obstacle[] {
    return this.cells.get(`${Math.floor(at.x / this.size)},${Math.floor(at.z / this.size)}`) ?? [];
  }

  /** Whether a body of `body` metres radius at `at` touches an obstacle. */
  hits(at: Vec, body: number): boolean {
    return this.near(at).some((o) => Math.hypot(o.at.x - at.x, o.at.z - at.z) < o.radius + body);
  }

  /** `at` pushed straight out of every obstacle it overlaps, so a body glides around round things. */
  pushOut(at: Vec, body: number): Vec {
    let p = at;
    for (let pass = 0; pass < 3; pass++) {
      let moved = false;
      for (const o of this.near(p)) {
        const dx = p.x - o.at.x;
        const dz = p.z - o.at.z;
        const d = Math.hypot(dx, dz);
        const min = o.radius + body + 0.001;
        if (d >= min) continue;
        const k = d === 0 ? 0 : min / d;
        p = d === 0 ? { x: o.at.x + min, z: o.at.z } : { x: o.at.x + dx * k, z: o.at.z + dz * k };
        moved = true;
      }
      if (!moved) break;
    }
    return p;
  }
}

/** Everything solid on the island: grown props, houses, the fountain and the dungeon gates' pillars. */
export function obstaclesOf(map: WorldMap, props: Prop[], extra: Obstacle[] = []): Obstacles {
  const list: Obstacle[] = props.filter((p) => BLOCKS[p.kind] > 0).map((p) => ({ at: p.at, radius: BLOCKS[p.kind] * p.scale }));
  for (const p of map.plots) list.push({ at: p.at, radius: houseRadius(p.model) });
  list.push({ at: map.plaza.at, radius: 1.6 });
  for (const g of map.dungeons) {
    const side = { x: Math.cos(g.turn) * 1.5, z: -Math.sin(g.turn) * 1.5 };
    list.push({ at: { x: g.at.x + side.x, z: g.at.z + side.z }, radius: 0.6 }, { at: { x: g.at.x - side.x, z: g.at.z - side.z }, radius: 0.6 });
    // Behind the arch is rock: the gate is entered with the button, not walked through.
    list.push({ at: { x: g.at.x - Math.sin(g.turn) * 1.2, z: g.at.z - Math.cos(g.turn) * 1.2 }, radius: 1.4 });
  }
  return new Obstacles([...list, ...extra]);
}

/** The avatar's radius. */
export const BODY = 0.35;

/** Whether the avatar may stand at `at`: on land or a deck, and clear of every obstacle. */
export function walkable(map: WorldMap, solid: Obstacles, at: Vec): boolean {
  if (decks(map).some((d) => onDeck(d, at))) return true;
  return !wet(map, at) && !solid.hits(at, BODY);
}

/** One step from `at` towards `to`: the whole way if free, else gliding around what is in the way, else sliding
 * along one axis (along a shore), else staying. */
export function slide(map: WorldMap, solid: Obstacles, at: Vec, to: Vec): Vec {
  if (walkable(map, solid, to)) return to;
  const around = solid.pushOut(to, BODY);
  // Gliding never moves further than the step itself, so a push cannot jump through a gap.
  const step = Math.hypot(to.x - at.x, to.z - at.z);
  if (around !== to && Math.hypot(around.x - at.x, around.z - at.z) <= step * 1.5 && walkable(map, solid, around)) return around;
  const alongX = { x: to.x, z: at.z };
  if (to.x !== at.x && walkable(map, solid, alongX)) return alongX;
  const alongZ = { x: at.x, z: to.z };
  if (to.z !== at.z && walkable(map, solid, alongZ)) return alongZ;
  return at;
}

/** The island's props, made once. */
let made: { map: WorldMap; props: Prop[]; solid: Obstacles } | null = null;
export function island(map: WorldMap = ISLAND): { props: Prop[]; solid: Obstacles } {
  if (made?.map !== map) {
    const props = scatter(map);
    made = { map, props, solid: obstaclesOf(map, props) };
  }
  return made;
}
