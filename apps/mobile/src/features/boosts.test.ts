import { describe, expect, it } from 'vitest';

import {
  BoostStore,
  KNOWN_BOOSTS,
  blockedTextKey,
  boostKindOf,
  boostKindTextKey,
  boostTextKey,
  isUsable,
  newRequestId,
  sortBoosts,
  statTextKey,
  type BoostItem,
  type BoostResult,
} from './boosts';
import type { Creature } from './quests';

const item = (key: string, kind: string, rarity: BoostItem['rarity'], count = 1): BoostItem => ({ key, kind, rarity, season: null, count, value: 10, stat: null });

describe('boost items', () => {
  it('knows what it has words and pictures for, and falls back for the rest', () => {
    expect(boostTextKey('xp_potion')).toBe('boost-xp_potion');
    expect(boostTextKey('moon_dust')).toBe('boost-unknown');
    expect(boostKindTextKey('potion')).toBe('boost-kind-potion');
    expect(boostKindTextKey('teleport')).toBe('boost-kind-unknown');
    expect(boostKindOf('health_tonic')).toBe('booster');
    expect(boostKindOf('moon_dust')).toBe('unknown');
    expect(statTextKey('speed')).toBe('stat-speed');
    expect(statTextKey('luck')).toBe('stat-unknown');
    expect(blockedTextKey('max_level')).toBe('boost-blocked-max_level');
    expect(blockedTextKey('stat_cap')).toBe('boost-blocked-stat_cap');
    expect(blockedTextKey('asleep')).toBe('boost-blocked-unknown');
    // Every known item has a kind the app can draw.
    for (const key of KNOWN_BOOSTS) expect(boostKindOf(key)).not.toBe('unknown');
  });

  it('cannot use an item or a kind it does not know, or one that is used up', () => {
    expect(isUsable(item('xp_potion', 'potion', 'rare'))).toBe(true);
    expect(isUsable(item('moon_dust', 'potion', 'rare'))).toBe(false);
    expect(isUsable(item('xp_potion', 'teleport', 'rare'))).toBe(false);
    expect(isUsable(item('xp_potion', 'potion', 'rare', 0))).toBe(false);
  });

  it('lists food first, then potions and boosters, rarer first, and drops what is used up', () => {
    const list = [item('t', 'booster', 'epic'), item('p', 'potion', 'rare'), item('f', 'food', 'common'), item('q', 'potion', 'legendary'), item('x', 'mystery', 'legendary'), item('gone', 'food', 'rare', 0)];
    expect(sortBoosts(list).map((i) => i.key)).toEqual(['f', 'q', 'p', 't', 'x']);
  });

  it('makes a different request id every time', () => {
    const ids = new Set(Array.from({ length: 50 }, newRequestId));
    expect(ids.size).toBe(50);
    for (const id of ids) expect(id.length).toBeLessThanOrEqual(64);
  });
});

const creature = { species: 'kettlefox' } as Creature;
const result = (count: number, used = true): BoostResult => ({
  item: 'xp_potion',
  species: 'kettlefox',
  used,
  blocked: null,
  experience_gained: 60,
  level_before: 1,
  level: 3,
  leveled_up: true,
  stat: null,
  stat_gained: 0,
  creature,
  count,
});

describe('the boost store', () => {
  it('keeps what it had when the server cannot be reached', async () => {
    let up = true;
    const http = (async () => {
      if (!up) throw new Error('network');
      return { items: [item('xp_potion', 'potion', 'rare', 2)], stat_bonus_cap: 8 };
    }) as never;
    const store = new BoostStore(http);
    await store.load();
    expect([store.loaded, store.items.length, store.statBonusCap]).toEqual([true, 1, 8]);
    up = false;
    await store.load();
    expect(store.items).toHaveLength(1);
  });

  it('asks for a preview without a real request id that could use anything', async () => {
    const calls: unknown[] = [];
    const http = (async (method: string, path: string, body?: unknown) => {
      calls.push({ method, path, body });
      return result(2, false);
    }) as never;
    const store = new BoostStore(http);
    await store.preview('xp_potion', 'kettlefox');
    expect(calls).toEqual([{ method: 'POST', path: '/api/boosts/preview', body: { item: 'xp_potion', species: 'kettlefox', request_id: 'preview' } }]);
  });

  it('retries a use with the same request id until the server answers, then with a new one', async () => {
    const ids: string[] = [];
    let fail = 2;
    const http = (async (_m: string, _p: string, body?: { request_id: string }) => {
      ids.push(body?.request_id ?? '');
      if (fail-- > 0) throw new Error('lost');
      return result(1);
    }) as never;
    const store = new BoostStore(http);
    store.items = [item('xp_potion', 'potion', 'rare', 2)];
    await expect(store.use('xp_potion', 'kettlefox')).rejects.toThrow();
    await expect(store.use('xp_potion', 'kettlefox')).rejects.toThrow();
    const answer = await store.use('xp_potion', 'kettlefox');
    expect(answer.count).toBe(1);
    expect(new Set(ids).size).toBe(1);
    expect(store.items[0].count).toBe(1);
    await store.use('xp_potion', 'kettlefox');
    expect(new Set(ids).size).toBe(2);
  });

  it('drops an item from the list when the last one is used', async () => {
    const http = (async () => result(0)) as never;
    const store = new BoostStore(http);
    store.items = [item('xp_potion', 'potion', 'rare', 1), item('hearty_stew', 'food', 'rare', 1)];
    await store.use('xp_potion', 'kettlefox');
    expect(store.items.map((i) => i.key)).toEqual(['hearty_stew']);
  });
});
