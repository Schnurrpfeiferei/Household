// Dungeons and creature battles (#260). The server owns the rules and every
// number; this file holds the protocol types, what the screens show from them
// (which actions can be used, how a turn plays back) and a small store.

import type { Creature } from './quests';

export type ActionKind = 'strike' | 'burst' | 'brace' | 'heart' | 'swap';
export const ACTIONS: Exclude<ActionKind, 'swap'>[] = ['strike', 'burst', 'brace', 'heart'];
export type Action = { kind: Exclude<ActionKind, 'swap'> } | { kind: 'swap'; to: number };

/** Focus a heart move needs. */
export const FOCUS_MAX = 3;

export interface Fighter {
  species: string;
  element: string;
  level: number;
  boss: boolean;
  health: number;
  max_health: number;
  attack: number;
  defense: number;
  speed: number;
  focus: number;
  cooldown: number;
  braced_last: boolean;
}

export interface BattleSide {
  active: number;
  fighters: Fighter[];
}

export interface BattleEvent {
  kind: 'strike' | 'burst' | 'brace' | 'heart' | 'swap' | 'faint' | 'send_in' | string;
  side: number;
  fighter: number;
  target: number | null;
  damage: number;
  effect: 'strong' | 'weak' | null;
  braced: boolean;
  health_after: number;
}

export type Outcome = 'won' | 'lost' | 'draw' | 'fled';

export interface Battle {
  id: number;
  kind: string;
  dungeon: string;
  floor: number;
  turn: number;
  you: BattleSide;
  foe: BattleSide;
  outcome: Outcome | null;
  events: BattleEvent[];
  reward: { chest: number; key: string } | null;
}

export interface Foe {
  species: string;
  element: string;
  level: number;
  boss: boolean;
}

export interface Floor {
  number: number;
  foes: Foe[];
  reward: string;
  cleared: boolean;
}

export interface Dungeon {
  key: string;
  element: string | null;
  min_level: number;
  floors: Floor[];
  cleared: number;
  locked: 'previous' | 'level' | string | null;
}

export interface DungeonsResponse {
  dungeons: Dungeon[];
  team_size: number;
  battle: number | null;
}

const KNOWN_DUNGEONS = ['mossy_burrow', 'tide_cave', 'ember_hollow', 'sky_spire', 'night_garden'];
/** The name of a dungeon; one the app does not know yet gets a general one. */
export const dungeonTextKey = (key: string) => (KNOWN_DUNGEONS.includes(key) ? `dungeon-${key}` : 'dungeon-unknown');
export const dungeonStoryKey = (key: string) => (KNOWN_DUNGEONS.includes(key) ? `dungeon-${key}-story` : 'dungeon-unknown-story');
/** Why a dungeon is closed, as a text key, or null when it is open. */
export const lockTextKey = (locked: string | null) => (locked === null ? null : locked === 'previous' || locked === 'level' ? `dungeon-locked-${locked}` : 'dungeon-locked-unknown');

/** The floor to fight next: the first one not cleared, or the last one when all are. */
export const nextFloor = (d: Dungeon): number => Math.min(d.cleared + 1, d.floors.length);
/** Whether a floor can be entered: cleared already, or the next one. */
export const floorOpen = (d: Dungeon, floor: number) => d.locked === null && floor <= d.cleared + 1;

/** The creatures that may join a team for `dungeon`: owned and at its level, the highest first. */
export const eligible = (creatures: Creature[], dungeon: Pick<Dungeon, 'min_level'>): Creature[] =>
  creatures
    .filter((c) => c.count > 0 && c.level >= dungeon.min_level)
    .sort((a, b) => b.level - a.level || b.stats.attack - a.stats.attack || a.species.localeCompare(b.species));

/** A first team: the strongest eligible creatures, up to `size`. */
export const suggestTeam = (creatures: Creature[], dungeon: Pick<Dungeon, 'min_level'>, size: number): string[] =>
  eligible(creatures, dungeon)
    .slice(0, size)
    .map((c) => c.species);

/** Adds `species` to the team or takes it out; a full team takes nothing more. */
export function toggleMember(team: string[], species: string, size: number): string[] {
  if (team.includes(species)) return team.filter((s) => s !== species);
  return team.length >= size ? team : [...team, species];
}

export const activeOf = (side: BattleSide): Fighter => side.fighters[side.active];

/** Whether an action can be used now, and if not, the text key of the reason. */
export function actionState(battle: Battle, kind: ActionKind): { ok: boolean; reason: string | null } {
  if (battle.outcome !== null) return { ok: false, reason: 'battle-over' };
  const me = activeOf(battle.you);
  switch (kind) {
    case 'burst':
      return me.cooldown > 0 ? { ok: false, reason: 'battle-burst-resting' } : { ok: true, reason: null };
    case 'heart':
      return me.focus < FOCUS_MAX ? { ok: false, reason: 'battle-heart-focus' } : { ok: true, reason: null };
    case 'swap':
      return swapTargets(battle).length === 0 ? { ok: false, reason: 'battle-swap-none' } : { ok: true, reason: null };
    case 'brace':
      return me.braced_last ? { ok: true, reason: 'battle-brace-again' } : { ok: true, reason: null };
    default:
      return { ok: true, reason: null };
  }
}

/** The creatures of the team that can come to the front. */
export const swapTargets = (battle: Battle): number[] =>
  battle.you.fighters.map((f, i) => (i !== battle.you.active && f.health > 0 ? i : -1)).filter((i) => i >= 0);

/**
 * The frames a screen plays back for one turn: the battle as it was before
 * (`before`), then after each event of `after`, and last `after` itself as the
 * server sent it. Only who is in front and health change between frames.
 */
export function playback(before: Battle, after: Battle): Battle[] {
  const clone = (b: Battle): Battle => JSON.parse(JSON.stringify(b)) as Battle;
  const now = clone(before);
  now.events = [];
  const frames: Battle[] = [clone(now)];
  after.events.forEach((e, i) => {
    const sides = [now.you, now.foe];
    if (e.kind === 'swap' || e.kind === 'send_in') sides[e.side].active = e.fighter;
    if (e.target !== null && e.damage > 0) {
      const hit = sides[1 - e.side]?.fighters[e.target];
      if (hit) hit.health = e.health_after;
    }
    now.events = after.events.slice(0, i + 1);
    frames.push(clone(now));
  });
  frames.push(after);
  return frames;
}

/** The text key and values of one event, for the battle log. */
export function eventText(e: BattleEvent, battle: Battle): { key: string; values: Record<string, string | number> } {
  const sides = [battle.you, battle.foe];
  const who = sides[e.side]?.fighters[e.fighter]?.species ?? '';
  const target = e.target !== null ? sides[1 - e.side]?.fighters[e.target]?.species ?? '' : '';
  const mine = e.side === 0 ? 'you' : 'foe';
  const values = { who, target, damage: e.damage };
  switch (e.kind) {
    case 'strike':
    case 'burst':
    case 'heart':
      return { key: `battle-log-${e.kind}-${mine}`, values };
    case 'brace':
      return { key: e.braced ? `battle-log-brace-${mine}` : `battle-log-brace-failed-${mine}`, values };
    case 'swap':
    case 'send_in':
    case 'faint':
      return { key: `battle-log-${e.kind.replace('_', '-')}-${mine}`, values };
    default:
      return { key: 'battle-log-unknown', values };
  }
}

/** The text of the effect of a hit, if it had one. */
export const effectTextKey = (e: BattleEvent) => (e.effect === 'strong' ? 'battle-effect-strong' : e.effect === 'weak' ? 'battle-effect-weak' : null);

/** 0 to 1: how much health a fighter has left. */
export const healthRatio = (f: Pick<Fighter, 'health' | 'max_health'>) => (f.max_health <= 0 ? 0 : Math.max(0, Math.min(1, f.health / f.max_health)));

type Http = <T>(method: string, path: string, body?: unknown) => Promise<T>;

/** Dungeons and the battle being fought. Online only: the server owns them. */
export class BattleStore {
  dungeons: Dungeon[] = [];
  teamSize = 3;
  /** The battle that is not finished, if the server said so. */
  open: number | null = null;
  loaded = false;
  constructor(private readonly http: Http) {}

  async load(): Promise<void> {
    try {
      const answer = await this.http<DungeonsResponse>('GET', '/api/dungeons');
      this.dungeons = answer.dungeons;
      this.teamSize = answer.team_size;
      this.open = answer.battle;
      this.loaded = true;
    } catch {
      // Offline, or an older server without dungeons: keep what is shown.
    }
  }

  find(key: string): Dungeon | undefined {
    return this.dungeons.find((d) => d.key === key);
  }

  start(dungeon: string, floor: number, team: string[]): Promise<Battle> {
    return this.http<Battle>('POST', '/api/battles', { dungeon, floor, team });
  }

  get(id: number): Promise<Battle> {
    return this.http<Battle>('GET', `/api/battles/${id}`);
  }

  /** Plays the person's action for `battle.turn`. A repeat of the same turn gets the same answer from the server. */
  act(battle: Battle, action: Action): Promise<Battle> {
    return this.http<Battle>('POST', `/api/battles/${battle.id}/turn`, { turn: battle.turn, action });
  }

  flee(id: number): Promise<Battle> {
    return this.http<Battle>('POST', `/api/battles/${id}/flee`);
  }
}
