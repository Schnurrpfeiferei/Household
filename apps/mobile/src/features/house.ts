// Houses (#257): every person has a room to decorate. The server owns the catalog, what each person owns and their
// layout, and checks every change; these rules mirror its checks so the app only offers moves that will pass.
import type { PocketItem, PocketResponse } from './pocket';

export interface Placed {
  piece: string;
  /** The top-left tile. */
  x: number;
  z: number;
  /** Quarter turns, 0 to 3. An odd turn swaps width and depth. */
  turn: number;
}

export interface HouseLayout {
  wallpaper: string;
  floor: string;
  pieces: Placed[];
}

export interface CatalogPiece {
  key: string;
  width: number;
  depth: number;
  /** Other pieces may stand on a rug. */
  rug: boolean;
  recipe: PocketItem[];
}

export interface HouseResponse {
  room: number;
  layout: HouseLayout;
  owned: { piece: string; count: number }[];
  catalog: CatalogPiece[];
  wallpapers: string[];
  floors: string[];
}

export interface VisitResponse {
  room: number;
  layout: HouseLayout;
}

/** The tiles a placed piece covers, or null when it leaves the room or the piece is unknown. */
export function footprint(catalog: CatalogPiece[], room: number, p: Placed): [number, number][] | null {
  const def = catalog.find((c) => c.key === p.piece);
  if (!def || p.turn < 0 || p.turn > 3 || p.x < 0 || p.z < 0) return null;
  const [w, d] = p.turn % 2 === 0 ? [def.width, def.depth] : [def.depth, def.width];
  if (p.x + w > room || p.z + d > room) return null;
  const tiles: [number, number][] = [];
  for (let x = p.x; x < p.x + w; x++) for (let z = p.z; z < p.z + d; z++) tiles.push([x, z]);
  return tiles;
}

/** Whether every piece is inside the room and no two of the same layer (rug or not) share a tile. */
export function fits(catalog: CatalogPiece[], room: number, pieces: Placed[]): boolean {
  const taken = new Set<string>();
  for (const p of pieces) {
    const tiles = footprint(catalog, room, p);
    if (!tiles) return false;
    const rug = catalog.find((c) => c.key === p.piece)?.rug ? 'r' : 'f';
    for (const [x, z] of tiles) {
      const key = `${rug}${x},${z}`;
      if (taken.has(key)) return false;
      taken.add(key);
    }
  }
  return true;
}

/** The index of the piece standing on a tile (a non-rug before a rug), or -1. */
export function pieceAt(catalog: CatalogPiece[], room: number, pieces: Placed[], x: number, z: number): number {
  let rug = -1;
  for (let i = pieces.length - 1; i >= 0; i--) {
    const tiles = footprint(catalog, room, pieces[i]);
    if (!tiles?.some(([tx, tz]) => tx === x && tz === z)) continue;
    if (!catalog.find((c) => c.key === pieces[i].piece)?.rug) return i;
    if (rug < 0) rug = i;
  }
  return rug;
}

/** How many of each piece are owned but not placed. */
export function spare(house: Pick<HouseResponse, 'owned'>, pieces: Placed[]): Record<string, number> {
  const out: Record<string, number> = {};
  for (const o of house.owned) out[o.piece] = o.count;
  for (const p of pieces) out[p.piece] = (out[p.piece] ?? 0) - 1;
  return out;
}

/** What crafting `piece` still lacks from the pocket: an empty list when it can be crafted. */
export function missing(piece: CatalogPiece, pocket: PocketItem[]): PocketItem[] {
  return piece.recipe
    .map((need) => ({ item: need.item, count: need.count - (pocket.find((p) => p.item === need.item)?.count ?? 0) }))
    .filter((m) => m.count > 0);
}

/**
 * The layout with `piece` placed at a tile, or null when it does not fit there. A piece that does not fit with its
 * top-left on the tile is tried shifted back so that its far edge stays in the room.
 */
export function place(catalog: CatalogPiece[], room: number, pieces: Placed[], piece: Placed): Placed[] | null {
  const def = catalog.find((c) => c.key === piece.piece);
  if (!def) return null;
  const [w, d] = piece.turn % 2 === 0 ? [def.width, def.depth] : [def.depth, def.width];
  const shifted = { ...piece, x: Math.max(0, Math.min(piece.x, room - w)), z: Math.max(0, Math.min(piece.z, room - d)) };
  const next = [...pieces, shifted];
  return fits(catalog, room, next) ? next : null;
}

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** The person's house. Online only: the server owns it. */
export class HouseStore {
  data: HouseResponse | null = null;
  constructor(private readonly http: Http) {}

  async load(): Promise<void> {
    this.data = await this.http<HouseResponse>('GET', '/api/house');
  }

  async save(layout: HouseLayout): Promise<void> {
    this.data = await this.http<HouseResponse>('PUT', '/api/house', layout);
  }

  /** Crafts one piece; returns the pocket after it. */
  async craft(piece: string): Promise<PocketResponse> {
    const answer = await this.http<{ house: HouseResponse; pocket: PocketResponse }>('POST', '/api/house/craft', { piece });
    this.data = answer.house;
    return answer.pocket;
  }

  /** The house of someone who shares a household. */
  visit(user: number): Promise<VisitResponse> {
    return this.http<VisitResponse>('GET', `/api/houses/${user}`);
  }
}
