// The island (#159, #254): a large original island of about 220 by 180 metres with named regions, a river with
// bridges, a pier, house plots in the village and five dungeon gates. Plain data and plain functions, so the rules
// (where land is, how high it is, which region a point is in) are tested without a screen, and a later map can come
// from the server as JSON in the same shape.
import type { Spot, Water } from './gather';
import type { Vec } from './motion';

export type Building = 'house' | 'farm_house' | 'house_cottage' | 'house_cabin';

export type RegionKey =
  | 'village'
  | 'whisperwood'
  | 'sunfall_beach'
  | 'mistbrook'
  | 'copper_hills'
  | 'bloom_meadow'
  | 'orchard'
  | 'highland'
  | 'lantern_grove';

export interface Region {
  key: RegionKey;
  /** The heart of the region: a point belongs to the nearest heart (the beach and the river are found first). */
  at: Vec;
  /** The colour of the grass there. */
  ground: string;
}

/** A walkable plank deck over water: a bridge or the pier. `length` runs along `turn`, `width` across it. */
export interface Deck {
  at: Vec;
  turn: number;
  length: number;
  width: number;
}

/** A place for a house in the village. Plot 0 is the person's own. */
export interface Plot {
  at: Vec;
  /** Which way the door faces, in radians (0: towards the camera). */
  turn: number;
  model: Building;
}

export interface DungeonGate {
  /** The dungeon's key on the server. */
  key: string;
  at: Vec;
  turn: number;
  region: RegionKey;
}

export interface WorldMap {
  version: 2;
  /** Seeds the scatter of trees, rocks and flowers, so every device sees the same island. */
  seed: number;
  /** Half the island's width (x) and depth (z) before the coast wobbles. */
  half: Vec;
  regions: Region[];
  river: { path: Vec[]; width: number };
  ponds: { at: Vec; radius: number }[];
  /** Dirt paths between the regions, drawn on the ground and kept free of trees. */
  paths: Vec[][];
  bridges: Deck[];
  pier: Deck;
  plots: Plot[];
  /** The village square with its fountain. */
  plaza: { at: Vec; radius: number };
  dungeons: DungeonGate[];
  /** Where the avatar starts. */
  start: Vec;
  /** Where an earned chest stands: beside the person's own house. */
  chest: Vec;
}

const v = (x: number, z: number): Vec => ({ x, z });

export const ISLAND: WorldMap = {
  version: 2,
  seed: 2026,
  half: v(112, 90),
  regions: [
    { key: 'village', at: v(0, 0), ground: '#9fd17f' },
    { key: 'whisperwood', at: v(-62, -18), ground: '#6fae63' },
    { key: 'bloom_meadow', at: v(-42, 38), ground: '#a8d878' },
    { key: 'orchard', at: v(52, 34), ground: '#9ccf6e' },
    { key: 'copper_hills', at: v(56, -36), ground: '#b9b277' },
    { key: 'highland', at: v(-4, -64), ground: '#8fbf8a' },
    { key: 'lantern_grove', at: v(92, 4), ground: '#5f9a7d' },
    // Found by distance to the coast and the river, not by their hearts; listed for names and colours.
    { key: 'sunfall_beach', at: v(0, 80), ground: '#ecd9a6' },
    { key: 'mistbrook', at: v(26, -10), ground: '#93c97c' },
  ],
  river: {
    path: [v(10, -78), v(16, -56), v(27, -34), v(27, -12), v(21, 8), v(27, 28), v(31, 52), v(36, 92)],
    width: 5,
  },
  ponds: [{ at: v(-50, 44), radius: 6 }],
  paths: [
    // Village to the forest, the meadow, the beach and the highland.
    [v(-6, 0), v(-30, -6), v(-56, -14), v(-68, -22)],
    [v(-4, 6), v(-22, 24), v(-38, 32)],
    [v(0, 8), v(2, 40), v(4, 70)],
    [v(0, -8), v(-2, -36), v(-2, -60)],
    // East over the bridges: hills, orchard, grove and the pier.
    [v(6, -2), v(18, -14), v(27, -20), v(36, -20), v(50, -32), v(60, -40)],
    [v(6, 4), v(16, 16), v(24.9, 21), v(36, 26), v(50, 32)],
    [v(36, -20), v(62, -6), v(88, 4)],
    [v(-2, -50), v(17, -54), v(40, -48), v(60, -42)],
    [v(4, 70), v(14, 80)],
  ],
  bridges: [
    { at: v(27, -20), turn: Math.PI / 2, length: 9, width: 3.2 },
    { at: v(24.9, 21), turn: 1.86, length: 9, width: 3.2 },
    { at: v(17, -54), turn: 1.95, length: 9, width: 3.2 },
  ],
  pier: { at: v(14, 86), turn: 0, length: 16, width: 3 },
  plots: [
    { at: v(-9, -9), turn: 0.25, model: 'house' },
    { at: v(9, -9), turn: -0.25, model: 'farm_house' },
    { at: v(-15, 3), turn: 0.9, model: 'house' },
    { at: v(15, 3), turn: -0.9, model: 'house_cottage' },
    { at: v(0, -17), turn: 0, model: 'farm_house' },
    { at: v(-8, 14), turn: 2.6, model: 'house_cabin' },
  ],
  plaza: { at: v(0, 0), radius: 6 },
  dungeons: [
    { key: 'mossy_burrow', at: v(-72, -26), turn: 0.4, region: 'whisperwood' },
    { key: 'ember_hollow', at: v(52, -46), turn: -0.5, region: 'copper_hills' },
    { key: 'tide_cave', at: v(-34, 78), turn: 2.8, region: 'sunfall_beach' },
    { key: 'sky_spire', at: v(-2, -72), turn: 0, region: 'highland' },
    { key: 'night_garden', at: v(96, 6), turn: -1.4, region: 'lantern_grove' },
  ],
  start: v(0, 4),
  chest: v(-5.5, -6.5),
};

/** Linear interpolation and a smooth 0-to-1 step. */
export const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
export const smooth = (edge0: number, edge1: number, x: number) => {
  const t = Math.min(1, Math.max(0, (x - edge0) / (edge1 - edge0)));
  return t * t * (3 - 2 * t);
};

/** How far `at` lies inside the coast, in metres (negative: in the sea). The coast wobbles around an ellipse. */
export function inland(map: WorldMap, at: Vec): number {
  const angle = Math.atan2(at.z / map.half.z, at.x / map.half.x);
  const wobble = 1 + 0.07 * Math.sin(3 * angle + 1.1) + 0.05 * Math.sin(5 * angle + 2.3) + 0.025 * Math.sin(11 * angle + 0.4);
  const rx = map.half.x * wobble;
  const rz = map.half.z * wobble;
  // Distance along the ray from the centre: exact for a circle and close enough for a gentle ellipse.
  const d = Math.hypot(at.x, at.z);
  const edge = d === 0 ? Math.min(rx, rz) : 1 / Math.hypot(at.x / d / rx, at.z / d / rz);
  return edge - d;
}

/** The distance from `at` to the line through `a` and `b`, kept within the segment. */
export function toSegment(at: Vec, a: Vec, b: Vec): number {
  const dx = b.x - a.x;
  const dz = b.z - a.z;
  const l = dx * dx + dz * dz;
  const t = l === 0 ? 0 : Math.max(0, Math.min(1, ((at.x - a.x) * dx + (at.z - a.z) * dz) / l));
  return Math.hypot(at.x - (a.x + dx * t), at.z - (a.z + dz * t));
}

/** The distance from `at` to a polyline. */
export function toLine(at: Vec, line: Vec[]): number {
  let best = Infinity;
  for (let i = 1; i < line.length; i++) best = Math.min(best, toSegment(at, line[i - 1], line[i]));
  return best;
}

/** Whether `at` stands on a deck (a bridge or the pier). */
export function onDeck(deck: Deck, at: Vec, margin = 0): boolean {
  const dx = at.x - deck.at.x;
  const dz = at.z - deck.at.z;
  // `turn` 0 runs the length along +z, like a door that faces the camera.
  const along = dx * Math.sin(deck.turn) + dz * Math.cos(deck.turn);
  const across = dx * Math.cos(deck.turn) - dz * Math.sin(deck.turn);
  return Math.abs(along) <= deck.length / 2 + margin && Math.abs(across) <= deck.width / 2 + margin;
}

export const decks = (map: WorldMap): Deck[] => [...map.bridges, map.pier];

/** Whether `at` is open water: the sea, the river or a pond. */
export function wet(map: WorldMap, at: Vec): boolean {
  if (inland(map, at) < 0.5) return true;
  if (toLine(at, map.river.path) < map.river.width / 2) return true;
  return map.ponds.some((p) => Math.hypot(at.x - p.at.x, at.z - p.at.z) < p.radius);
}

export const SEA = -0.3;
const DECK = 0.35;

/** Gentle bumps of the hills and the raised highland, in metres. */
function relief(map: WorldMap, at: Vec): number {
  const hills = map.regions.find((r) => r.key === 'copper_hills')!.at;
  const high = map.regions.find((r) => r.key === 'highland')!.at;
  const bump = (cx: number, cz: number, h: number, r: number) => h * Math.exp(-((at.x - cx) ** 2 + (at.z - cz) ** 2) / (r * r));
  const lumps =
    bump(hills.x, hills.z, 3.2, 14) + bump(hills.x + 16, hills.z + 10, 2.4, 10) + bump(hills.x - 14, hills.z - 8, 2.8, 11) + bump(hills.x + 6, hills.z - 18, 2, 9);
  const plateau = 2.6 * (1 - smooth(18, 34, Math.hypot(at.x - high.x, (at.z - high.z) * 1.4)));
  const swell = 0.25 * Math.sin(at.x * 0.11) * Math.cos(at.z * 0.09);
  return Math.max(lumps, plateau) + swell;
}

/** The height of the ground at `at`: beaches slope into the sea, the river and ponds are cut below the water. */
export function groundAt(map: WorldMap, at: Vec): number {
  const coast = inland(map, at);
  let h = coast < 0 ? lerp(0.1, -2.5, smooth(0, 8, -coast)) : lerp(0.1, 0.35, smooth(0, 10, coast)) + relief(map, at) * smooth(8, 22, coast);
  const river = toLine(at, map.river.path) - map.river.width / 2;
  if (river < 3) h = lerp(-1.2, h, smooth(-map.river.width / 2, 3, river));
  for (const p of map.ponds) {
    const d = Math.hypot(at.x - p.at.x, at.z - p.at.z) - p.radius;
    if (d < 2.5) h = lerp(-1.2, h, smooth(-p.radius, 2.5, d));
  }
  return h;
}

/** Where the feet stand: on a deck its planks, else the ground. */
export function standAt(map: WorldMap, at: Vec): number {
  return decks(map).some((d) => onDeck(d, at)) ? DECK : Math.max(groundAt(map, at), SEA);
}

/** The region a point is in: the beach along the coast, the river's banks, otherwise the nearest region's heart. */
export function regionAt(map: WorldMap, at: Vec): RegionKey {
  if (inland(map, at) < 12 || onDeck(map.pier, at)) return 'sunfall_beach';
  if (toLine(at, map.river.path) < 7) return 'mistbrook';
  let best: RegionKey = 'village';
  let distance = Infinity;
  for (const r of map.regions) {
    if (r.key === 'sunfall_beach' || r.key === 'mistbrook') continue;
    const d = Math.hypot(at.x - r.at.x, at.z - r.at.z) - (r.key === 'village' ? 6 : 0);
    if (d < distance) {
      best = r.key;
      distance = d;
    }
  }
  return best;
}

/** Something in reach that the action button uses. */
export type Place =
  | { key: 'chest'; at: Vec }
  | { key: 'dungeon'; at: Vec; dungeon: string }
  | { key: 'home'; at: Vec; plot: number }
  /** A household member's house, by plot. */
  | { key: 'visit'; at: Vec; plot: number }
  /** Something to gather: the action names the kind (shake, pick, chop...). */
  | { key: 'gather'; at: Vec; spot: Spot }
  /** Water to fish in; `spot` is today's next fishing spot key there. */
  | { key: 'fish'; at: Vec; water: Water; spot: string };

/** Whether two places are the same thing, so the action button changes only when it should. */
export const samePlace = (a: Place | null, b: Place | null) =>
  a === b || (!!a && !!b && a.key === b.key && a.at.x === b.at.x && a.at.z === b.at.z && (a.key !== 'gather' || (b.key === 'gather' && a.spot.key === b.spot.key)) && (a.key !== 'fish' || (b.key === 'fish' && a.spot === b.spot)));

/** The front step of a house or gate: `gap` metres out of its door. */
export const doorstep = (at: Vec, turn: number, gap: number): Vec => ({ x: at.x + Math.sin(turn) * gap, z: at.z + Math.cos(turn) * gap });

/** The thing in reach of `at` that the action button would use, the nearest first, or null. `neighbours` is how many
 * plots after the person's own have a household member living there. */
export function nearPlace(map: WorldMap, at: Vec, chest = false, neighbours = 0): Place | null {
  const near = (p: Vec, reach: number) => Math.hypot(p.x - at.x, p.z - at.z) <= reach;
  if (chest && near(map.chest, 1.6)) return { key: 'chest', at: map.chest };
  for (const g of map.dungeons) {
    const step = doorstep(g.at, g.turn, 1.6);
    if (near(step, 2)) return { key: 'dungeon', at: g.at, dungeon: g.key };
  }
  const home = map.plots[0];
  if (home && near(doorstep(home.at, home.turn, 2.6), 1.8)) return { key: 'home', at: home.at, plot: 0 };
  for (let plot = 1; plot <= Math.min(neighbours, map.plots.length - 1); plot++) {
    const p = map.plots[plot];
    if (near(doorstep(p.at, p.turn, 2.6), 1.8)) return { key: 'visit', at: p.at, plot };
  }
  return null;
}
