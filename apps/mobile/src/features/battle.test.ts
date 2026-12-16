import { describe, expect, it } from 'vitest';

import {
  actionState,
  dungeonTextKey,
  eligible,
  eventText,
  floorOpen,
  healthRatio,
  lockTextKey,
  nextFloor,
  playback,
  suggestTeam,
  swapTargets,
  toggleMember,
  type Battle,
  type Dungeon,
  type Fighter,
} from './battle';
import type { Creature } from './quests';

const fighter = (species: string, over: Partial<Fighter> = {}): Fighter => ({
  species,
  element: 'plant',
  level: 5,
  boss: false,
  health: 20,
  max_health: 20,
  attack: 10,
  defense: 10,
  speed: 10,
  focus: 0,
  cooldown: 0,
  braced_last: false,
  ...over,
});

const battle = (over: Partial<Battle> = {}): Battle => ({
  id: 1,
  kind: 'dungeon',
  dungeon: 'mossy_burrow',
  floor: 1,
  turn: 0,
  you: { active: 0, fighters: [fighter('wickling'), fighter('pebblet')] },
  foe: { active: 0, fighters: [fighter('mossling'), fighter('sprouty')] },
  outcome: null,
  events: [],
  reward: null,
  ...over,
});

const creature = (species: string, level: number, count = 1): Creature => ({
  species,
  rarity: 'common',
  element: 'plant',
  count,
  season: null,
  first_at_ms: 0,
  level,
  experience: 0,
  next_level_experience: 20,
  stats: { health: 10, attack: level, defense: 10, speed: 10 },
  bonus: { health: 0, attack: 0, defense: 0, speed: 0 },
  companion: false,
});

const dungeon = (over: Partial<Dungeon> = {}): Dungeon => ({
  key: 'tide_cave',
  element: 'water',
  min_level: 5,
  floors: [1, 2, 3].map((n) => ({ number: n, foes: [], reward: 'boost', cleared: false })),
  cleared: 0,
  locked: null,
  ...over,
});

describe('dungeons', () => {
  it('names known dungeons and falls back for new ones', () => {
    expect(dungeonTextKey('tide_cave')).toBe('dungeon-tide_cave');
    expect(dungeonTextKey('lava_lake')).toBe('dungeon-unknown');
    expect(lockTextKey(null)).toBeNull();
    expect(lockTextKey('level')).toBe('dungeon-locked-level');
    expect(lockTextKey('moon')).toBe('dungeon-locked-unknown');
  });

  it('opens floors in order', () => {
    const d = dungeon({ cleared: 1 });
    expect(nextFloor(d)).toBe(2);
    expect(floorOpen(d, 2)).toBe(true);
    expect(floorOpen(d, 3)).toBe(false);
    expect(nextFloor(dungeon({ cleared: 3 }))).toBe(3);
    expect(floorOpen(dungeon({ locked: 'previous' }), 1)).toBe(false);
  });

  it('suggests the strongest creatures at the level, and a team has room for three', () => {
    const mine = [creature('a', 4), creature('b', 9), creature('c', 5), creature('d', 7), creature('e', 30, 0)];
    expect(eligible(mine, dungeon()).map((c) => c.species)).toEqual(['b', 'd', 'c']);
    expect(suggestTeam(mine, dungeon(), 2)).toEqual(['b', 'd']);
    expect(toggleMember(['b'], 'd', 2)).toEqual(['b', 'd']);
    expect(toggleMember(['b', 'd'], 'c', 2)).toEqual(['b', 'd']);
    expect(toggleMember(['b', 'd'], 'b', 2)).toEqual(['d']);
  });
});

describe('battle actions', () => {
  it('says why an action cannot be used', () => {
    const b = battle();
    expect(actionState(b, 'strike').ok).toBe(true);
    expect(actionState(b, 'heart')).toEqual({ ok: false, reason: 'battle-heart-focus' });
    b.you.fighters[0].focus = 3;
    expect(actionState(b, 'heart').ok).toBe(true);
    b.you.fighters[0].cooldown = 2;
    expect(actionState(b, 'burst')).toEqual({ ok: false, reason: 'battle-burst-resting' });
    b.you.fighters[0].braced_last = true;
    expect(actionState(b, 'brace')).toEqual({ ok: true, reason: 'battle-brace-again' });
    expect(swapTargets(b)).toEqual([1]);
    b.you.fighters[1].health = 0;
    expect(actionState(b, 'swap')).toEqual({ ok: false, reason: 'battle-swap-none' });
    expect(actionState(battle({ outcome: 'won' }), 'strike').ok).toBe(false);
  });

  it('plays a turn back one event at a time', () => {
    const before = battle();
    const after = battle({
      turn: 1,
      foe: { active: 1, fighters: [fighter('mossling', { health: 0 }), fighter('sprouty')] },
      you: { active: 0, fighters: [fighter('wickling', { health: 14, focus: 1 }), fighter('pebblet')] },
      events: [
        { kind: 'strike', side: 1, fighter: 0, target: 0, damage: 6, effect: null, braced: false, health_after: 14 },
        { kind: 'burst', side: 0, fighter: 0, target: 0, damage: 20, effect: 'strong', braced: false, health_after: 0 },
        { kind: 'faint', side: 1, fighter: 0, target: null, damage: 0, effect: null, braced: false, health_after: 0 },
        { kind: 'send_in', side: 1, fighter: 1, target: null, damage: 0, effect: null, braced: false, health_after: 0 },
      ],
    });
    const frames = playback(before, after);
    expect(frames).toHaveLength(6);
    expect(frames[0].you.fighters[0].health).toBe(20);
    expect(frames[1].you.fighters[0].health).toBe(14);
    expect(frames[1].foe.fighters[0].health).toBe(20);
    expect(frames[2].foe.fighters[0].health).toBe(0);
    expect(frames[3].foe.active).toBe(0);
    expect(frames[4].foe.active).toBe(1);
    expect(frames[4].events).toHaveLength(4);
    expect(frames[5]).toBe(after);
  });

  it('words each event from the side that did it', () => {
    const b = battle();
    const hit = { kind: 'burst', side: 0, fighter: 0, target: 1, damage: 7, effect: null, braced: false, health_after: 3 } as const;
    expect(eventText(hit, b)).toEqual({ key: 'battle-log-burst-you', values: { who: 'wickling', target: 'sprouty', damage: 7 } });
    expect(eventText({ ...hit, kind: 'brace', side: 1, target: null, braced: false }, b).key).toBe('battle-log-brace-failed-foe');
    expect(eventText({ ...hit, kind: 'send_in', side: 1 }, b).key).toBe('battle-log-send-in-foe');
    expect(eventText({ ...hit, kind: 'thunder' }, b).key).toBe('battle-log-unknown');
    expect(healthRatio({ health: 5, max_health: 20 })).toBe(0.25);
    expect(healthRatio({ health: 5, max_health: 0 })).toBe(0);
  });
});
