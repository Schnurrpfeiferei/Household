// Things to do on the island (#256): which props can be gathered and what each gives, the day's dig spots, and the
// fishing rules. Plain numbers, so they are tested without a screen. The server checks every gather (#255).
import type { SpotKind } from '../features/pocket';
import { decks, inland, onDeck, regionAt, toLine, wet, type WorldMap } from './map';
import type { Vec } from './motion';
import { random, type Prop } from './scatter';

/** A place where something can be gathered once a day. */
export interface Spot {
  /** The server's spot key, `<kind>:<name>`. */
  key: string;
  kind: SpotKind;
  item: string;
  at: Vec;
  /** The prop it belongs to, so a picked one can be hidden. */
  prop?: number;
}

const FRUIT = ['apple', 'orange', 'pear'];
/** Same order as the flower palette in Props.tsx: pink, yellow, white, violet, orange. */
const FLOWERS = ['flower_pink', 'flower_yellow', 'flower_white', 'flower_violet', 'flower_orange'];
const SHELLS = ['shell_scallop', 'shell_conch', 'sand_dollar', 'coral'];
const STONES = ['stone', 'stone', 'clay', 'copper_ore'];
const FOSSILS = ['fossil_ammonite', 'fossil_trilobite', 'fossil_fern'];

/** The gathering spots of the island's props: fruit trees, flowers, shells, forest trees, hill rocks and glowcaps. */
export function propSpots(map: WorldMap, props: Prop[]): Spot[] {
  const out: Spot[] = [];
  props.forEach((p, i) => {
    const region = regionAt(map, p.at);
    const spot = (kind: SpotKind, item: string): Spot => ({ key: `${kind}:${i}`, kind, item, at: p.at, prop: i });
    if (p.kind === 'fruit_tree') out.push(spot('fruit', FRUIT[p.tint % FRUIT.length]));
    else if (p.kind === 'flower') out.push(spot('flower', FLOWERS[p.tint % FLOWERS.length]));
    else if (p.kind === 'shell') out.push(spot('shell', SHELLS[p.tint % SHELLS.length]));
    else if ((p.kind === 'pine' || p.kind === 'oak') && region === 'whisperwood') out.push(spot('wood', p.kind === 'pine' ? 'softwood' : 'wood'));
    else if ((p.kind === 'rock' || p.kind === 'boulder') && region === 'copper_hills') out.push(spot('stone', STONES[p.tint % STONES.length]));
    else if (p.kind === 'mushroom' && region === 'lantern_grove') out.push(spot('mushroom', 'glowcap'));
  });
  return out;
}

/** A number for a day such as `2026-12-16`, to seed what changes daily. */
export const daySeed = (day: string) => [...day].reduce((h, c) => (Math.imul(h, 31) + c.charCodeAt(0)) >>> 0, 7);

/** Today's dig spots: six cracks in the ground in open places, somewhere else every day. */
export function digSpots(map: WorldMap, day: string, count = 6): Spot[] {
  const rand = random(daySeed(day));
  const out: Spot[] = [];
  for (let tries = 0; out.length < count && tries < 500; tries++) {
    const at = { x: (rand() * 2 - 1) * map.half.x * 0.85, z: (rand() * 2 - 1) * map.half.z * 0.85 };
    const pick = rand();
    if (wet(map, at) || inland(map, at) < 6) continue;
    if (Math.hypot(at.x - map.plaza.at.x, at.z - map.plaza.at.z) < 14) continue;
    if (map.paths.some((p) => toLine(at, p) < 2) || toLine(at, map.river.path) < 6) continue;
    out.push({ key: `fossil:${out.length}`, kind: 'fossil', item: FOSSILS[Math.floor(pick * FOSSILS.length)], at });
  }
  return out;
}

/** The spot within `reach` of `at` that has not been picked today, the nearest first, or null. */
export function nearSpot(spots: Spot[], at: Vec, picked: ReadonlySet<string>, reach = 2): Spot | null {
  let best: Spot | null = null;
  let distance = reach;
  for (const s of spots) {
    const d = Math.hypot(s.at.x - at.x, s.at.z - at.z);
    if (d <= distance && !picked.has(s.key)) {
      best = s;
      distance = d;
    }
  }
  return best;
}

/** Where a line can be cast: the sea (from the beach or the pier), the river or a pond. */
export type Water = 'sea' | 'river' | 'pond';

/** The water within casting reach of `at`, or null. The avatar must stand on dry ground or a deck. */
export function waterNear(map: WorldMap, at: Vec, reach = 2.2): Water | null {
  if (wet(map, at) && !decks(map).some((d) => onDeck(d, at))) return null;
  const offsets = [0, Math.PI / 2, Math.PI, (3 * Math.PI) / 2, Math.PI / 4, (3 * Math.PI) / 4, (5 * Math.PI) / 4, (7 * Math.PI) / 4];
  for (const a of offsets) {
    const p = { x: at.x + Math.sin(a) * reach, z: at.z + Math.cos(a) * reach };
    if (!wet(map, p)) continue;
    if (inland(map, p) < 0.5) return 'sea';
    if (toLine(p, map.river.path) < map.river.width / 2) return 'river';
    return 'pond';
  }
  return null;
}

/** How many fish each water gives a day. */
export const CATCHES = 5;

/** The next fishing spot key for `water` today, or null when its catches are used up. */
export function fishingSpot(water: Water, picked: ReadonlySet<string>): string | null {
  for (let n = 0; n < CATCHES; n++) {
    const key = `fish:${water}:${n}`;
    if (!picked.has(key)) return key;
  }
  return null;
}

/** Which fish live where, and when. Rare ones need the right hour. */
const FISH: Record<Water, { item: string; weight: number; hours?: [number, number] }[]> = {
  sea: [
    { item: 'sardine', weight: 5 },
    { item: 'mackerel', weight: 4 },
    { item: 'sea_bass', weight: 2 },
    { item: 'pufferfish', weight: 1 },
    { item: 'moonfish', weight: 1, hours: [20, 5] },
  ],
  river: [
    { item: 'minnow', weight: 5 },
    { item: 'trout', weight: 3 },
    { item: 'catfish', weight: 1, hours: [18, 6] },
  ],
  pond: [
    { item: 'minnow', weight: 3 },
    { item: 'carp', weight: 4 },
    { item: 'koi', weight: 1 },
  ],
};

const inHours = (hour: number, [from, to]: [number, number]) => (from <= to ? hour >= from && hour < to : hour >= from || hour < to);

/** The fish that bites in `water` at `hour`, for a roll from 0 to 1. */
export function fishFor(water: Water, hour: number, roll: number): string {
  const options = FISH[water].filter((f) => !f.hours || inHours(hour, f.hours));
  const total = options.reduce((s, f) => s + f.weight, 0);
  let left = roll * total;
  for (const f of options) {
    left -= f.weight;
    if (left < 0) return f.item;
  }
  return options[options.length - 1].item;
}

/** Fishing: the wait before a bite (1.5 to 5 seconds) and how long the bite lasts. */
export const BITE_WINDOW = 0.9;
export const biteAfter = (roll: number) => 1.5 + roll * 3.5;

/** Whether a press at `pressAt` seconds caught a bite that came at `biteAt`. Too early scares the fish. */
export function caught(pressAt: number, biteAt: number, window = BITE_WINDOW): 'caught' | 'early' | 'late' {
  if (pressAt < biteAt) return 'early';
  return pressAt <= biteAt + window ? 'caught' : 'late';
}
