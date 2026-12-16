// The world's pocket (#255, #256): what a person found on the island, kept on the server. Gathering names a spot and
// the item; the server gives each spot once a day (UTC) and refuses an item the spot cannot give.

export interface PocketItem {
  item: string;
  count: number;
}

export interface PocketResponse {
  /** The server's day (UTC), on which `gathered` resets. */
  day: string;
  items: PocketItem[];
  /** Spots used today: they look picked until tomorrow. */
  gathered: string[];
}

export interface GatherResponse {
  /** False when the spot was already used today. */
  added: boolean;
  pocket: PocketResponse;
}

/** A kind of gathering spot, the part of a spot key before the first `:`. */
export type SpotKind = 'fruit' | 'flower' | 'shell' | 'wood' | 'stone' | 'fossil' | 'mushroom' | 'fish';

/** Every item the world gives, by the kind of spot it comes from. The same list as the server's `src/world.rs`. */
export const WORLD_ITEMS: Record<SpotKind, string[]> = {
  fruit: ['apple', 'orange', 'pear'],
  flower: ['flower_pink', 'flower_yellow', 'flower_white', 'flower_violet', 'flower_orange'],
  shell: ['shell_scallop', 'shell_conch', 'sand_dollar', 'coral'],
  wood: ['wood', 'softwood'],
  stone: ['stone', 'clay', 'copper_ore'],
  fossil: ['fossil_ammonite', 'fossil_trilobite', 'fossil_fern'],
  mushroom: ['glowcap'],
  fish: ['minnow', 'trout', 'carp', 'koi', 'catfish', 'sardine', 'mackerel', 'sea_bass', 'pufferfish', 'moonfish'],
};

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** The pocket. Online only: the server owns it. */
export class PocketStore {
  data: PocketResponse | null = null;
  constructor(private readonly http: Http) {}

  async load(): Promise<void> {
    try {
      this.data = await this.http<PocketResponse>('GET', '/api/world/pocket');
    } catch {
      // Offline, or an older server without a pocket: keep what is shown.
    }
  }

  /** Takes `item` from `spot`. Returns whether it was added; the pocket is updated either way. */
  async gather(spot: string, item: string): Promise<boolean> {
    const answer = await this.http<GatherResponse>('POST', '/api/world/gather', { spot, item });
    this.data = answer.pocket;
    return answer.added;
  }

  count(item: string): number {
    return this.data?.items.find((i) => i.item === item)?.count ?? 0;
  }

  /** Whether `spot` was used today. */
  picked(spot: string): boolean {
    return !!this.data?.gathered.includes(spot);
  }
}
