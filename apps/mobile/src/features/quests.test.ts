import { describe, expect, it } from 'vitest';

import { BURST_MS, CHARGE_MS, OPEN_CLIP_POP, PARTICLES, openClipTime, openingFrame, particleAt, particles, totalMs } from './chestOpening';
import {
  KNOWN_SPECIES,
  Rewards,
  creatureLook,
  creatureTextKey,
  chestTextKey,
  daysLeftInWeek,
  elementTextKey,
  experienceRatio,
  filterByElement,
  isMaxed,
  groupChests,
  questDone,
  questRatio,
  questTextKey,
  sortCreatures,
  type Creature,
  type Rarity,
} from './quests';

const RARITIES: Rarity[] = ['common', 'rare', 'epic', 'legendary'];

const base: Creature = {
  species: 'kettlefox',
  rarity: 'rare',
  element: 'fire',
  count: 1,
  season: null,
  first_at_ms: null,
  level: 1,
  experience: 0,
  next_level_experience: 20,
  stats: { health: 16, attack: 18, defense: 10, speed: 16 },
  bonus: { health: 0, attack: 0, defense: 0, speed: 0 },
  companion: false,
};

describe('quests', () => {
  it('measures progress and never goes past done', () => {
    expect(questRatio({ goal: 4, progress: 1 })).toBe(0.25);
    expect(questRatio({ goal: 2, progress: 5 })).toBe(1);
    expect(questRatio({ goal: 0, progress: 0 })).toBe(1);
    expect(questDone({ goal: 2, progress: 2 })).toBe(true);
    expect(questDone({ goal: 2, progress: 1 })).toBe(false);
  });

  it('falls back to a general text for a kind from a newer server', () => {
    expect(questTextKey('task_done')).toBe('quest-task_done');
    expect(questTextKey('walk_the_dog')).toBe('quest-unknown');
    expect(creatureTextKey('mossling')).toBe('creature-mossling');
    expect(creatureTextKey('christmas_elf')).toBe('creature-unknown');
  });

  it('groups chests by kind', () => {
    const chest = (id: number, key: string) => ({ id, key, earned_at_ms: 0, season: null, drops: 'creature' });
    expect(groupChests([chest(1, 'wooden'), chest(2, 'golden'), chest(3, 'wooden')])).toEqual([
      { key: 'wooden', ids: [1, 3] },
      { key: 'golden', ids: [2] },
    ]);
  });

  it('lists rarer creatures first and found before missing', () => {
    const c = (species: string, rarity: Rarity, count: number): Creature => ({ ...base, species, rarity, count });
    const sorted = sortCreatures([c('b', 'common', 1), c('a', 'common', 0), c('z', 'legendary', 0), c('y', 'common', 2)]);
    expect(sorted.map((x) => x.species)).toEqual(['z', 'b', 'y', 'a']);
  });
});

describe('creature looks', () => {
  it('are the same every time and differ between species', () => {
    expect(creatureLook('mossling', 'common')).toEqual(creatureLook('mossling', 'common'));
    const looks = new Set(KNOWN_SPECIES.map((s) => JSON.stringify(creatureLook(s, 'common'))));
    expect(looks.size).toBe(KNOWN_SPECIES.length);
    expect(creatureLook('never_seen_before', 'epic').hue).toBeGreaterThanOrEqual(0);
  });
});

describe('opening a chest', () => {
  it('pops the lid of the 3D chest exactly at the burst, for every rarity', () => {
    for (const rarity of ['common', 'rare', 'epic', 'legendary'] as const) {
      expect(openClipTime(0, rarity, 3.2)).toEqual({ time: 0, done: false });
      expect(openClipTime(CHARGE_MS[rarity], rarity, 3.2).time).toBeCloseTo(OPEN_CLIP_POP);
      expect(openClipTime(CHARGE_MS[rarity] / 2, rarity, 3.2).time).toBeCloseTo(OPEN_CLIP_POP / 2);
    }
  });
  it('runs the 3D clip in real time after the burst and then rests open', () => {
    expect(openClipTime(CHARGE_MS.common + 1000, 'common', 3.2).time).toBeCloseTo(OPEN_CLIP_POP + 1);
    expect(openClipTime(CHARGE_MS.common + 5000, 'common', 3.2)).toEqual({ time: 3.2, done: true });
  });

  it.each(RARITIES)('%s charges, bursts, then shows the creature and comes to rest', (rarity) => {
    const end = totalMs(rarity);
    expect(openingFrame(0, rarity).phase).toBe('charge');
    expect(openingFrame(0, rarity).creature.scale).toBe(0);
    expect(openingFrame(CHARGE_MS[rarity] + 10, rarity).phase).toBe('burst');
    expect(openingFrame(CHARGE_MS[rarity] + 10, rarity).flash).toBeGreaterThan(0.9);
    const last = openingFrame(end + 500, rarity);
    expect(last.phase).toBe('reveal');
    expect(last.creature).toEqual({ scale: 1, opacity: 1 });
    expect(last.banner).toBe(1);
    expect(last.lid).toBe(1);
    expect(last.flash).toBe(0);
  });

  it('shakes harder as it charges, and harder for a rarer chest', () => {
    const swing = (t: number, r: Rarity) => {
      let max = 0;
      for (let i = 0; i < 200; i++) max = Math.max(max, Math.abs(openingFrame(t + i * 4, r).shake.rotation));
      return max;
    };
    expect(swing(900, 'common')).toBeGreaterThan(swing(0, 'common'));
    expect(swing(1000, 'legendary')).toBeGreaterThan(swing(1000, 'common'));
  });

  it('builds up longer and throws more for a rarer creature', () => {
    for (let i = 1; i < RARITIES.length; i++) {
      expect(CHARGE_MS[RARITIES[i]]).toBeGreaterThan(CHARGE_MS[RARITIES[i - 1]]);
      expect(PARTICLES[RARITIES[i]]).toBeGreaterThan(PARTICLES[RARITIES[i - 1]]);
    }
    expect(particles(1, 'legendary')).toHaveLength(PARTICLES.legendary);
  });

  it('shows the rarity colour only near the end of the charge', () => {
    expect(openingFrame(100, 'epic').tell).toBe(0);
    expect(openingFrame(CHARGE_MS.epic - 50, 'epic').tell).toBeGreaterThan(0.9);
  });

  it('throws the same pieces for the same seed and lets them fall and fade', () => {
    expect(particles(7, 'rare')).toEqual(particles(7, 'rare'));
    const [p] = particles(7, 'rare');
    expect(Math.abs(particleAt(p, 0).x)).toBe(0);
    expect(particleAt(p, 0).opacity).toBe(1);
    expect(particleAt(p, 4).opacity).toBe(0);
    expect(particleAt(p, 3).y).toBeGreaterThan(particleAt(p, 1).y);
    expect(BURST_MS).toBeGreaterThan(0);
  });
});

describe('the rewards store', () => {
  const chest = { id: 5, key: 'wooden', earned_at_ms: 1, season: null, drops: 'creature' };
  const opened = { chest: 5, chest_key: 'wooden', kind: 'creature', species: 'mossling', rarity: 'common', element: 'plant', season: null, is_new: true, count: 1, experience_gained: 0, level: 1, leveled_up: false, experience: 0, next_level_experience: 20, item: null, slot: null };

  it('keeps what it had when the server cannot be reached', async () => {
    let up = true;
    const http = (async (method: string, path: string) => {
      if (!up) throw new Error('network');
      if (path === '/api/quests') return { day: '2026-12-07', quests: [{ id: 1, key: 'tasks_1', kind: 'task_done', goal: 1, progress: 0, chest: 'wooden', chest_id: null }] };
      if (path === '/api/chests') return { chests: [chest] };
      throw new Error(`${method} ${path}`);
    }) as never;
    const rewards = new Rewards(http);
    await rewards.load();
    expect(rewards.loaded).toBe(true);
    expect(rewards.quests).toHaveLength(1);
    up = false;
    await rewards.load();
    expect(rewards.quests).toHaveLength(1);
    expect(rewards.chests).toEqual([chest]);
  });

  it('shows the creature the server rolled and takes the chest from the list', async () => {
    const calls: string[] = [];
    const http = (async (method: string, path: string) => {
      calls.push(`${method} ${path}`);
      if (method === 'POST') return opened;
      if (path === '/api/chests') return { chests: [chest] };
      if (path === '/api/quests') return { day: 'd', quests: [] };
      return { creatures: [] };
    }) as never;
    const rewards = new Rewards(http);
    await rewards.load();
    expect(await rewards.open(5)).toEqual(opened);
    expect(rewards.chests).toEqual([]);
    expect(rewards.creatures).toEqual([]);
    expect(calls).toContain('POST /api/chests/5/open');
  });

  it('picks the companion on the server and keeps the collection it answers with', async () => {
    const calls: { method: string; path: string; body?: unknown }[] = [];
    const http = (async (method: string, path: string, body?: unknown) => {
      calls.push({ method, path, body });
      return { creatures: [{ ...base, companion: true }, { ...base, species: 'mossling', companion: false }] };
    }) as never;
    const rewards = new Rewards(http);
    expect(rewards.companion()).toBeNull();
    await rewards.setCompanion('kettlefox');
    expect(calls).toEqual([{ method: 'PUT', path: '/api/companion', body: { species: 'kettlefox' } }]);
    expect(rewards.companion()?.species).toBe('kettlefox');
    await rewards.setCompanion(null);
    expect(calls[1].body).toEqual({ species: null });
  });

  it('asks for the collection again after a sync only when it is needed', async () => {
    const paths: string[] = [];
    const http = (async (_method: string, path: string) => {
      paths.push(path);
      if (path === '/api/quests') return { day: 'd', quests: [] };
      if (path === '/api/chests') return { chests: [] };
      return { creatures: [{ ...base, companion: paths.length > 6 }] };
    }) as never;
    const rewards = new Rewards(http);
    await rewards.refresh();
    expect(paths.filter((p) => p === '/api/creatures')).toHaveLength(1);
    await rewards.refresh();
    // No companion yet, and the collection is known: no new request for it.
    expect(paths.filter((p) => p === '/api/creatures')).toHaveLength(1);
    rewards.creatures = [{ ...base, companion: true }];
    await rewards.refresh();
    expect(paths.filter((p) => p === '/api/creatures')).toHaveLength(2);
  });
});

describe('habit and weekly quests', () => {
  const quest = (id: number, kind: string) => ({ id, key: kind, kind, goal: 2, progress: 0, chest: 'royal', chest_id: null });

  it('has words for the habit kinds, the weekly kinds and the royal chest', () => {
    for (const kind of ['meal_cooked', 'shopping_ticked', 'routine_done', 'any_activity', 'dailies_cleared']) {
      expect(questTextKey(kind)).toBe(`quest-${kind}`);
    }
    expect(chestTextKey('royal')).toBe('chest-royal');
  });

  it('counts the days left in the week, today included', () => {
    expect(daysLeftInWeek('2026-12-14', '2026-12-20')).toBe(7);
    expect(daysLeftInWeek('2026-12-16', '2026-12-20')).toBe(5);
    expect(daysLeftInWeek('2026-12-20', '2026-12-20')).toBe(1);
    expect(daysLeftInWeek('2026-12-16', '')).toBe(0);
    expect(daysLeftInWeek('2026-12-21', '2026-12-20')).toBe(0);
  });

  it('reads weekly quests, and none from an older server', async () => {
    let weekly = true;
    const http = (async (_method: string, path: string) => {
      if (path === '/api/chests') return { chests: [] };
      return weekly
        ? { day: '2026-12-16', quests: [], weekly: [quest(7, 'meal_cooked'), quest(8, 'dailies_cleared')], week_ends: '2026-12-20' }
        : { day: '2026-12-16', quests: [] };
    }) as never;
    const rewards = new Rewards(http);
    await rewards.load();
    expect(rewards.weekly.map((q) => q.kind)).toEqual(['meal_cooked', 'dailies_cleared']);
    expect(rewards.weekEnds).toBe('2026-12-20');
    weekly = false;
    await rewards.load();
    expect(rewards.weekly).toEqual([]);
    expect(rewards.weekEnds).toBe('');
  });

  it('reports a cooked recipe the server knows, then reads the quests again', async () => {
    const calls: string[] = [];
    let down = false;
    const http = (async (method: string, path: string) => {
      calls.push(`${method} ${path}`);
      if (down) throw new Error('network');
      if (path === '/api/chests') return { chests: [] };
      if (path === '/api/quests') return { day: 'd', quests: [] };
      return null;
    }) as never;
    const rewards = new Rewards(http);
    await rewards.cooked(0);
    expect(calls).toEqual([]);
    await rewards.cooked(12);
    expect(calls).toEqual(['POST /api/recipes/12/cooked', 'GET /api/quests', 'GET /api/chests']);
    down = true;
    await expect(rewards.cooked(12)).resolves.toBeUndefined();
  });
});

describe('elements and levels', () => {
  it('names the elements it knows and falls back for a newer one', () => {
    expect(elementTextKey('fire')).toBe('element-fire');
    expect(elementTextKey('water')).toBe('element-water');
    expect(elementTextKey('plant')).toBe('element-plant');
    expect(elementTextKey('light')).toBe('element-unknown');
  });

  it('filters the collection by element, with unknown ones apart', () => {
    const list = [base, { ...base, species: 'a', element: 'water' }, { ...base, species: 'b', element: 'light' }];
    expect(filterByElement(list, null)).toHaveLength(3);
    expect(filterByElement(list, 'fire').map((c) => c.species)).toEqual(['kettlefox']);
    expect(filterByElement(list, 'water').map((c) => c.species)).toEqual(['a']);
    expect(filterByElement(list, 'plant')).toEqual([]);
    expect(filterByElement(list, 'unknown').map((c) => c.species)).toEqual(['b']);
  });

  it('measures the experience bar and knows the level cap', () => {
    expect(experienceRatio({ experience: 5, next_level_experience: 20 })).toBe(0.25);
    expect(experienceRatio({ experience: 40, next_level_experience: 20 })).toBe(1);
    expect(experienceRatio({ experience: 0, next_level_experience: null })).toBe(1);
    expect(isMaxed({ next_level_experience: null })).toBe(true);
    expect(isMaxed({ next_level_experience: 25 })).toBe(false);
  });
});
