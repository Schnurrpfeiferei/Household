// Boost items: one-use items for creatures. The server decides what drops,
// what a person has and what a use does, and answers a preview with exactly
// what a use would do. This file holds the types of the protocol, what the
// app has words and pictures for, and the small store the screens read.

import type { Creature, Rarity, Stats } from './quests';

export type BoostKind = 'food' | 'potion' | 'booster';
export const BOOST_KINDS: BoostKind[] = ['food', 'potion', 'booster'];

export interface BoostItem {
  key: string;
  /** A newer server may add kinds. */
  kind: string;
  rarity: Rarity;
  season: string | null;
  count: number;
  /** Experience of food and potions, the gain of a booster. */
  value: number;
  stat: string | null;
}

export interface BoostsResponse {
  items: BoostItem[];
  stat_bonus_cap: number;
}

export type Blocked = 'max_level' | 'stat_cap';

export interface BoostResult {
  item: string;
  species: string;
  used: boolean;
  /** Why nothing happens (the item is kept); a newer server may add reasons. */
  blocked: string | null;
  experience_gained: number;
  level_before: number;
  level: number;
  leveled_up: boolean;
  stat: string | null;
  stat_gained: number;
  creature: Creature;
  count: number;
}

/** The items the app has a name and a picture for. Any other is shown as a mystery item and cannot be used. */
export const KNOWN_BOOSTS = [
  'berry_snack',
  'hearty_stew',
  'xp_potion',
  'great_xp_potion',
  'grand_xp_elixir',
  'health_tonic',
  'attack_tonic',
  'defense_tonic',
  'speed_tonic',
];

/** What kind each known item is, so that its picture is known before the inventory is. */
const KIND_OF: Record<string, BoostKind> = {
  berry_snack: 'food',
  hearty_stew: 'food',
  xp_potion: 'potion',
  great_xp_potion: 'potion',
  grand_xp_elixir: 'potion',
  health_tonic: 'booster',
  attack_tonic: 'booster',
  defense_tonic: 'booster',
  speed_tonic: 'booster',
};
export const boostKindOf = (key: string): string => KIND_OF[key] ?? 'unknown';

export const isKnownBoost = (key: string) => KNOWN_BOOSTS.includes(key);
export const boostTextKey = (key: string) => (isKnownBoost(key) ? `boost-${key}` : 'boost-unknown');
export const isBoostKind = (kind: string): kind is BoostKind => (BOOST_KINDS as string[]).includes(kind);
export const boostKindTextKey = (kind: string) => (isBoostKind(kind) ? `boost-kind-${kind}` : 'boost-kind-unknown');
/** An item can be used when the app knows both it and its kind. */
export const isUsable = (item: Pick<BoostItem, 'key' | 'kind' | 'count'>) => item.count > 0 && isKnownBoost(item.key) && isBoostKind(item.kind);
export const blockedTextKey = (reason: string) => (reason === 'max_level' || reason === 'stat_cap' ? `boost-blocked-${reason}` : 'boost-blocked-unknown');

const STATS: (keyof Stats)[] = ['health', 'attack', 'defense', 'speed'];
/** The text of a stat's name; a stat from a newer server gets a general one. */
export const statTextKey = (stat: string) => ((STATS as string[]).includes(stat) ? `stat-${stat}` : 'stat-unknown');

/** Items of a kind first (food, potions, boosters), rarer first within one, and the ones the app does not know last. */
export function sortBoosts(items: BoostItem[]): BoostItem[] {
  const rank = (r: Rarity) => ['common', 'rare', 'epic', 'legendary'].indexOf(r);
  const kind = (k: string) => (isBoostKind(k) ? BOOST_KINDS.indexOf(k) : BOOST_KINDS.length);
  return items
    .filter((i) => i.count > 0)
    .sort((a, b) => kind(a.kind) - kind(b.kind) || rank(b.rarity) - rank(a.rarity) || a.key.localeCompare(b.key));
}

/** A request id for one attempt to use an item. */
export function newRequestId(): string {
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`;
}

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** The person's boost items as the server last said them. Online only: the server owns them. */
export class BoostStore {
  items: BoostItem[] = [];
  statBonusCap = 10;
  loaded = false;
  /** The request id of an attempt that has not been answered, by item and species, so that a retry uses one item only. */
  private pending = new Map<string, string>();

  constructor(private readonly http: Http) {}

  async load(): Promise<void> {
    try {
      const answer = await this.http<BoostsResponse>('GET', '/api/boosts');
      this.items = answer.items;
      this.statBonusCap = answer.stat_bonus_cap;
      this.loaded = true;
    } catch {
      // Offline, or an older server without boosts: keep what is shown.
    }
  }

  /** What using `item` on `species` would do, from the server. */
  preview(item: string, species: string): Promise<BoostResult> {
    return this.http<BoostResult>('POST', '/api/boosts/preview', { item, species, request_id: 'preview' });
  }

  /**
   * Uses `item` on `species`. The request id is kept until the server answers,
   * so a retry after a lost answer is the same request and uses one item only.
   */
  async use(item: string, species: string): Promise<BoostResult> {
    const key = `${item}\n${species}`;
    const id = this.pending.get(key) ?? newRequestId();
    this.pending.set(key, id);
    const result = await this.http<BoostResult>('POST', '/api/boosts/use', { item, species, request_id: id });
    this.pending.delete(key);
    const have = this.items.find((i) => i.key === item);
    if (have) have.count = result.count;
    this.items = this.items.filter((i) => i.count > 0);
    return result;
  }
}
