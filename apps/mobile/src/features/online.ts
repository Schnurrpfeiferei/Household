// Online play through a Hub (#281 to #287). The app only talks to its own
// server, which talks to the Hub; this file holds the protocol types, what the
// screens show from them and a small store. Nothing here works offline.

import type { BattleEvent, Fighter, Outcome } from './battle';
import type { Stats } from './quests';
import type { RecipeFields } from './recipes';

export interface OnlineResponse {
  /** The server is connected to a Hub. */
  available: boolean;
  opted_in: boolean;
  public_name: string | null;
  share_stats: boolean;
  friend_code: string | null;
}

export interface SnapshotCreature {
  species: string;
  level: number;
  bonus: Stats;
  stats: Stats;
}

export interface DuelSummary {
  id: number;
  at_ms: number;
  attacked: boolean;
  opponent: string;
  opponent_instance: string;
  outcome: Outcome;
  ranked: boolean;
  rating_change: number;
}

export interface Arena {
  team: SnapshotCreature[];
  rating: number;
  wins: number;
  losses: number;
  draws: number;
  duels_today: number;
  duels_per_day: number;
  /** The server is out of probation, so ratings move. */
  ranked: boolean;
  recent: DuelSummary[];
}

export interface Duel {
  summary: DuelSummary;
  you: Fighter[];
  foe: Fighter[];
  events: BattleEvent[];
  rating: number;
}

export type Board = 'pvp' | 'raid' | 'season' | 'tasks_done' | 'meals_cooked' | 'quests_done';
export const BOARDS: Board[] = ['pvp', 'raid', 'season', 'tasks_done', 'meals_cooked', 'quests_done'];
export type Scope = 'global' | 'instance';

export interface LeaderboardEntry {
  rank: number;
  name: string;
  instance: string;
  value: number;
  you: boolean;
}

export interface Leaderboard {
  board: Board;
  scope: Scope;
  verified: boolean;
  top: LeaderboardEntry[];
  you: LeaderboardEntry | null;
}

export interface LeagueRow {
  rank: number;
  name: string;
  points: number;
  you: boolean;
}

export interface League {
  week: string;
  division: number | null;
  divisions: number;
  group: LeagueRow[];
  last: { week: string; division: number; rank: number; points: number; moved: number } | null;
}

export type RewardKind = 'chest' | 'piece';
export interface Reward {
  kind: RewardKind;
  key: string;
}

export interface SeasonTier {
  tier: number;
  points: number;
  reward: Reward;
  claimed: boolean;
}

export interface Season {
  key: string;
  ends_on: string;
  points: number;
  tiers: SeasonTier[];
}

export interface Friend {
  id: number;
  name: string;
  instance: string;
}

export interface Friends {
  friends: Friend[];
  incoming: Friend[];
  outgoing: Friend[];
}

export interface Visit {
  friend: Friend;
  house: { wallpaper: string; floor: string; pieces: { piece: string }[] } | null;
  creatures: { species: string; level: number }[];
  likes: number;
  liked_today: boolean;
}

export type TradeKind = 'piece' | 'creature' | 'item';
export interface TradeItem {
  kind: TradeKind;
  key: string;
  count: number;
}
export type TradeStatus = 'open' | 'done' | 'declined' | 'cancelled';
export type TradeMove = 'accept' | 'decline' | 'cancel';

export interface Trade {
  id: number;
  mine: boolean;
  other: Friend;
  give: TradeItem;
  want: TradeItem;
  status: TradeStatus;
  claimed: boolean;
  at_ms: number;
}

export interface Gift {
  id: number;
  from: Friend;
  item: string;
  count: number;
  at_ms: number;
}

export interface Inbox {
  gifts: Gift[];
  trades: Trade[];
  likes_today: number;
}

export type EventMetric = 'tasks_done' | 'meals_cooked' | 'quests_done';

export interface GlobalEvent {
  id: number;
  title: string;
  metric: EventMetric;
  goal: number;
  starts_on: string;
  ends_on: string;
  progress: number;
  yours: number;
  reward: Reward;
  claimed: boolean;
}

export interface Raid {
  id: number;
  title: string;
  species: string;
  level: number;
  health: number;
  remaining: number;
  starts_on: string;
  ends_on: string;
  reward: Reward;
  your_damage: number;
  hit_today: boolean;
  claimed: boolean;
}

export interface RaidHit {
  damage: number;
  you: Fighter[];
  foe: Fighter[];
  events: BattleEvent[];
  raid: Raid;
}

export interface SharedRecipeSummary {
  id: number;
  title: string;
  tags: string[];
  author: string;
  instance: string;
  cooks: number;
  mine: boolean;
  at_ms: number;
}

export interface SharedRecipe {
  summary: SharedRecipeSummary;
  recipe: RecipeFields;
}

// ---- What the screens show ----

/** The longest public name the Hub takes. */
export const MAX_PUBLIC_NAME = 30;

/** A public name as it is sent, or null when it cannot be used. */
export function publicName(text: string): string | null {
  const name = text.trim().replace(/\s+/g, ' ');
  return name.length > 0 && [...name].length <= MAX_PUBLIC_NAME ? name : null;
}

/** A friend code as typed, as the Hub knows it: letters and digits, upper case. */
export const friendCode = (text: string) => text.replace(/[^a-z0-9]/gi, '').toUpperCase();

/** Boards the Hub computed itself; the others are what servers say, marked unverified. */
export const boardVerified = (board: Board) => board === 'pvp' || board === 'raid';

/** 0 to 1, for a progress bar. */
export const ratio = (done: number, goal: number) => (goal <= 0 ? 1 : Math.max(0, Math.min(1, done / goal)));

/** Duels left today. */
export const duelsLeft = (a: Pick<Arena, 'duels_today' | 'duels_per_day'>) => Math.max(0, a.duels_per_day - a.duels_today);

/** Tiers whose points are reached and that are not claimed yet. */
export const claimableTiers = (s: Season) => s.tiers.filter((t) => !t.claimed && s.points >= t.points);

/** The next tier to reach, if any. */
export const nextTier = (s: Season) => s.tiers.find((t) => s.points < t.points) ?? null;

/** An event's reward can be taken: its goal is met, the person added to it, and they have not taken it. */
export const eventClaimable = (e: GlobalEvent) => e.progress >= e.goal && e.yours > 0 && !e.claimed;

/** Whether `today` (`YYYY-MM-DD`) is within the event. */
export const eventRunning = (e: Pick<GlobalEvent, 'starts_on' | 'ends_on'>, today: string) => e.starts_on <= today && today <= e.ends_on;

/** The raid can be hit now: the boss stands, it has not ended and the person has not hit today. */
export const raidHittable = (r: Raid, today: string) => r.remaining > 0 && today <= r.ends_on && !r.hit_today;

/** A raid's reward can be taken: the boss is down and the person hit it. */
export const raidClaimable = (r: Raid) => r.remaining === 0 && r.your_damage > 0 && !r.claimed;

/** What a trade still needs from the person: an answer, a cancel, a claim or nothing. */
export function tradeStep(t: Trade): 'answer' | 'cancel' | 'claim' | null {
  if (t.status === 'open') return t.mine ? 'cancel' : 'answer';
  if (t.mine && !t.claimed && (t.status === 'done' || t.status === 'declined')) return 'claim';
  return null;
}

/** How many things in the inbox wait for the person. */
export const inboxCount = (i: Inbox) => i.gifts.length + i.trades.filter((t) => tradeStep(t) === 'answer' || tradeStep(t) === 'claim').length;

/** The text key of what a reward or a trade item is, with `count` for its amount. */
export function thingTextKey(kind: RewardKind | TradeKind, key: string): string {
  switch (kind) {
    case 'chest':
      return `chest-${key}`;
    case 'piece':
      return `house-piece-${key}`;
    case 'creature':
      return `creature-${key}`;
    default:
      return `world-item-${key}`;
  }
}

/** The text keys of error codes the online screens explain. */
const ONLINE_ERRORS: Record<string, string> = {
  hub_unavailable: 'online-error-hub-unavailable',
  not_opted_in: 'online-error-not-opted-in',
  daily_limit: 'online-error-daily-limit',
  already_claimed: 'online-error-already-claimed',
  not_friends: 'online-error-not-friends',
  implausible: 'online-error-implausible',
  instance_banned: 'online-error-banned',
  not_found: 'online-error-not-found',
};

export const onlineErrorKey = (code: string | undefined) => (code && ONLINE_ERRORS[code]) || 'online-error-generic';

// ---- The store ----

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** Online play. Every answer comes from the server, which asks the Hub. */
export class OnlineStore {
  state: OnlineResponse | null = null;
  constructor(private readonly http: Http) {}

  async load(): Promise<OnlineResponse> {
    this.state = await this.http<OnlineResponse>('GET', '/api/online');
    return this.state;
  }

  async join(publicName: string, shareStats: boolean): Promise<OnlineResponse> {
    this.state = await this.http<OnlineResponse>('PUT', '/api/online', { public_name: publicName, share_stats: shareStats });
    return this.state;
  }

  async leave(): Promise<OnlineResponse> {
    this.state = await this.http<OnlineResponse>('DELETE', '/api/online');
    return this.state;
  }

  arena = () => this.http<Arena>('GET', '/api/online/arena');
  setTeam = (species: string[]) => this.http<Arena>('PUT', '/api/online/team', { species });
  fight = () => this.http<Duel>('POST', '/api/online/duels');
  duel = (id: number) => this.http<Duel>('GET', `/api/online/duels/${id}`);
  leaderboard = (board: Board, scope: Scope) => this.http<Leaderboard>('GET', `/api/online/leaderboards/${board}?scope=${scope}`);
  league = () => this.http<League>('GET', '/api/online/league');
  season = () => this.http<Season>('GET', '/api/online/season');
  claimTier = (tier: number) => this.http<Reward>('POST', `/api/online/season/tiers/${tier}`);

  friends = () => this.http<Friends>('GET', '/api/online/friends');
  addFriend = (code: string) => this.http<Friends>('POST', '/api/online/friends', { code: friendCode(code) });
  acceptFriend = (id: number) => this.http<Friends>('POST', `/api/online/friends/${id}/accept`);
  removeFriend = (id: number) => this.http<Friends>('DELETE', `/api/online/friends/${id}`);
  visit = (id: number) => this.http<Visit>('GET', `/api/online/friends/${id}/visit`);
  like = (id: number) => this.http<Visit>('POST', `/api/online/friends/${id}/like`);
  gift = (id: number, item: string, count: number) => this.http<Inbox>('POST', `/api/online/friends/${id}/gift`, { item, count });
  inbox = () => this.http<Inbox>('GET', '/api/online/inbox');
  claimGift = (id: number) => this.http<TradeItem>('POST', `/api/online/gifts/${id}/claim`);
  offerTrade = (friend: number, give: TradeItem, want: TradeItem) => this.http<Trade>('POST', '/api/online/trades', { friend, give, want });
  actTrade = (id: number, action: TradeMove) => this.http<Trade>('POST', `/api/online/trades/${id}`, { action });
  claimTrade = (id: number) => this.http<TradeItem>('POST', `/api/online/trades/${id}/claim`);

  events = () => this.http<{ events: GlobalEvent[] }>('GET', '/api/online/events');
  claimEvent = (id: number) => this.http<Reward>('POST', `/api/online/events/${id}/claim`);
  raid = () => this.http<{ raid: Raid | null }>('GET', '/api/online/raid');
  attackRaid = () => this.http<RaidHit>('POST', '/api/online/raid/attack');
  claimRaid = (id: number) => this.http<Reward>('POST', `/api/online/raid/${id}/claim`);

  recipes = (search: string) =>
    this.http<{ recipes: SharedRecipeSummary[] }>('GET', `/api/online/recipes${search.trim() ? `?search=${encodeURIComponent(search.trim())}` : ''}`);
  shareRecipe = (recipe: number) => this.http<SharedRecipeSummary>('POST', '/api/online/recipes', { recipe });
  recipe = (id: number) => this.http<SharedRecipe>('GET', `/api/online/recipes/${id}`);
  copyRecipe = (id: number, key: string) => this.http<{ id: number }>('POST', `/api/online/recipes/${id}/copy`, { key, space: { kind: 'personal' } });
}
