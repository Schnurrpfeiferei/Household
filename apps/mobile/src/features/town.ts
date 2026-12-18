// Towns (#314): every person decorates their own island. The server keeps the decorations and checks the catalog,
// the island's bounds and the limit; these rules mirror its checks and add the ones only the map knows (dry land,
// not on a house, a gate, the plaza or another decoration), so the app only offers places that will pass.
import { decks, doorGap, doorstep, houseRadius, onDeck, wet, type WorldMap } from '../world/map';
import type { Vec } from '../world/motion';

export interface TownPiece {
  piece: string;
  /** Metres from the village square. */
  x: number;
  z: number;
  /** Eighths of a turn, 0 to 7. */
  turn: number;
}

export interface TownLayout {
  pieces: TownPiece[];
}

export interface TownCatalogPiece {
  key: string;
  group: string;
}

export interface TownResponse {
  layout: TownLayout;
  catalog: TownCatalogPiece[];
  max: number;
}

/** The groups of the editor's tray, in order. */
export const TOWN_GROUPS = ['houses', 'village', 'garden', 'nature'] as const;

/** How each decoration is drawn and walked around: its height and footprint in metres, and its radius to walk
 * around (0: walked through). Unknown keys get a small default. */
export interface TownSize {
  height: number;
  width: number;
  radius: number;
}
const HOUSE: TownSize = { height: 3.6, width: 4, radius: 2.1 };
export const TOWN_SIZES: Record<string, TownSize> = {
  house_cottage: HOUSE,
  house_cabin: HOUSE,
  house_windmill: { height: 5.5, width: 4.2, radius: 2.1 },
  house_bakery: HOUSE,
  house_tower: { height: 6, width: 3, radius: 1.6 },
  house_treehouse: { height: 5, width: 4.2, radius: 1.8 },
  house_mushroom: { height: 4, width: 3.8, radius: 1.9 },
  house_lighthouse: { height: 7, width: 3.4, radius: 1.7 },
  lamp_post: { height: 2.8, width: 0.8, radius: 0.25 },
  bench: { height: 1, width: 1.8, radius: 0.5 },
  well: { height: 2.3, width: 1.9, radius: 0.95 },
  market_stall: { height: 2.6, width: 2.8, radius: 1.3 },
  mailbox: { height: 1.3, width: 0.6, radius: 0.25 },
  signpost: { height: 2, width: 1, radius: 0.25 },
  fence: { height: 0.9, width: 2.2, radius: 0.5 },
  barrel: { height: 1, width: 0.8, radius: 0.4 },
  crate_stack: { height: 1.4, width: 1.4, radius: 0.65 },
  cart: { height: 1.4, width: 2.2, radius: 0.9 },
  picnic_table: { height: 1, width: 2, radius: 0.95 },
  campfire: { height: 0.8, width: 1.3, radius: 0.6 },
  creature_statue: { height: 1.8, width: 1.2, radius: 0.6 },
  flower_bed: { height: 0.7, width: 2, radius: 0.55 },
  hedge: { height: 1.2, width: 2, radius: 0.7 },
  garden_arch: { height: 2.5, width: 2, radius: 0 },
  haybale: { height: 1.1, width: 1.3, radius: 0.6 },
  scarecrow: { height: 2, width: 1.4, radius: 0.3 },
  pumpkin_patch: { height: 0.7, width: 2, radius: 0 },
  oak: { height: 3.4, width: 3, radius: 0.55 },
  pine: { height: 3.7, width: 2.4, radius: 0.5 },
  palm: { height: 3.3, width: 3, radius: 0.35 },
  cherry_tree: { height: 3.3, width: 3.2, radius: 0.5 },
  birch: { height: 4, width: 2, radius: 0.35 },
  maple_autumn: { height: 3.4, width: 3, radius: 0.5 },
  bush: { height: 1, width: 1.2, radius: 0.45 },
  boulder: { height: 2, width: 2.6, radius: 1.2 },
  rock: { height: 0.75, width: 1, radius: 0.45 },
  mushroom: { height: 0.6, width: 0.6, radius: 0 },
};
export const townSize = (key: string): TownSize => TOWN_SIZES[key] ?? { height: 1, width: 1, radius: 0.4 };

/** The turn of a piece in radians. */
export const townTurn = (turn: number) => (turn * Math.PI) / 4;

/** A position snapped to a quarter metre, so pieces line up. */
export const snap = (at: Vec): Vec => ({ x: Math.round(at.x * 4) / 4, z: Math.round(at.z * 4) / 4 });

/**
 * Whether `piece` may stand at `at` on `map` next to `others`: on dry land and off the decks, clear of the plaza's
 * fountain, the houses and their front steps, the dungeon gates, the chest and the other decorations.
 */
export function canPlace(map: WorldMap, others: TownPiece[], piece: string, at: Vec): boolean {
  const size = townSize(piece);
  const room = Math.max(size.radius, 0.3);
  if (Math.abs(at.x) > map.half.x || Math.abs(at.z) > map.half.z) return false;
  if (wet(map, at)) return false;
  // The footprint's edge must be dry too, so nothing hangs over the water.
  for (let i = 0; i < 8; i++) {
    const a = (i * Math.PI) / 4;
    if (wet(map, { x: at.x + Math.cos(a) * room, z: at.z + Math.sin(a) * room })) return false;
  }
  if (decks(map).some((d) => onDeck(d, at, room))) return false;
  const near = (p: Vec, r: number) => Math.hypot(p.x - at.x, p.z - at.z) < r;
  if (near(map.plaza.at, 1.8 + room)) return false;
  for (const plot of map.plots) {
    if (near(plot.at, houseRadius(plot.model) + room)) return false;
    if (near(doorstep(plot.at, plot.turn, doorGap(plot.model)), 1 + room)) return false;
  }
  if (map.dungeons.some((g) => near(g.at, 2.6 + room) || near(doorstep(g.at, g.turn, 1.6), 1.2 + room))) return false;
  if (near(map.chest, 1 + room)) return false;
  return !others.some((o) => near(o, Math.max(townSize(o.piece).radius, 0.3) + room - 0.15));
}

/** The index of the decoration nearest `at` within reach of a tap, or -1. */
export function pieceNear(pieces: TownPiece[], at: Vec): number {
  let best = -1;
  let distance = Infinity;
  pieces.forEach((p, i) => {
    const d = Math.hypot(p.x - at.x, p.z - at.z);
    if (d < Math.max(townSize(p.piece).radius, 0.5) + 0.6 && d < distance) {
      best = i;
      distance = d;
    }
  });
  return best;
}

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** The person's town. Online only: the server owns it. */
export class TownStore {
  data: TownResponse | null = null;
  constructor(private readonly http: Http) {}

  async load(): Promise<void> {
    this.data = await this.http<TownResponse>('GET', '/api/town');
  }

  async save(layout: TownLayout): Promise<void> {
    this.data = await this.http<TownResponse>('PUT', '/api/town', layout);
  }
}
