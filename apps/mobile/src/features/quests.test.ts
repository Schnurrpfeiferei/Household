import { describe, expect, it } from 'vitest';

import { BURST_MS, CHARGE_MS, PARTICLES, openingFrame, particleAt, particles, totalMs } from './chestOpening';
import {
  KNOWN_SPECIES,
  Rewards,
  creatureLook,
  creatureTextKey,
  groupChests,
  questDone,
  questRatio,
  questTextKey,
  sortCreatures,
  type Creature,
  type Rarity,
} from './quests';

const RARITIES: Rarity[] = ['common', 'rare', 'epic', 'legendary'];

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
    const chest = (id: number, key: string) => ({ id, key, earned_at_ms: 0, season: null });
    expect(groupChests([chest(1, 'wooden'), chest(2, 'golden'), chest(3, 'wooden')])).toEqual([
      { key: 'wooden', ids: [1, 3] },
      { key: 'golden', ids: [2] },
    ]);
  });

  it('lists rarer creatures first and found before missing', () => {
    const c = (species: string, rarity: Rarity, count: number): Creature => ({ species, rarity, count, season: null, first_at_ms: null });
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
  const chest = { id: 5, key: 'wooden', earned_at_ms: 1, season: null };
  const opened = { chest: 5, chest_key: 'wooden', species: 'mossling', rarity: 'common', season: null, is_new: true, count: 1 };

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
});
