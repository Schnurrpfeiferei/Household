import { describe, expect, it } from 'vitest';

import {
  OnlineStore,
  boardVerified,
  claimableTiers,
  duelsLeft,
  eventClaimable,
  eventRunning,
  friendCode,
  inboxCount,
  nextTier,
  onlineErrorKey,
  publicName,
  raidClaimable,
  raidHittable,
  ratio,
  thingTextKey,
  tradeStep,
  type GlobalEvent,
  type Inbox,
  type Raid,
  type Season,
  type Trade,
} from './online';

const reward = { kind: 'chest' as const, key: 'wooden' };
const friend = { id: 2, name: 'Bea', instance: 'Friends' };
const trade = (over: Partial<Trade>): Trade => ({
  id: 1,
  mine: false,
  other: friend,
  give: { kind: 'item', key: 'wood', count: 2 },
  want: { kind: 'item', key: 'stone', count: 1 },
  status: 'open',
  claimed: false,
  at_ms: 0,
  ...over,
});

describe('opting in', () => {
  it('takes a tidy public name of up to 30 characters', () => {
    expect(publicName('  Ada   Lovelace ')).toBe('Ada Lovelace');
    expect(publicName('   ')).toBeNull();
    expect(publicName('x'.repeat(31))).toBeNull();
  });

  it('reads a friend code however it was typed', () => {
    expect(friendCode(' ab-12 cd ')).toBe('AB12CD');
  });
});

describe('what the screens show', () => {
  it('marks only boards the Hub computed as verified', () => {
    expect(boardVerified('pvp')).toBe(true);
    expect(boardVerified('raid')).toBe(true);
    for (const board of ['season', 'tasks_done', 'meals_cooked', 'quests_done'] as const) expect(boardVerified(board)).toBe(false);
  });

  it('keeps ratios and duels in range', () => {
    expect(ratio(5, 10)).toBe(0.5);
    expect(ratio(15, 10)).toBe(1);
    expect(ratio(1, 0)).toBe(1);
    expect(duelsLeft({ duels_today: 12, duels_per_day: 10 })).toBe(0);
  });

  it('offers season tiers once their points are reached', () => {
    const season: Season = {
      key: '2027-Q1',
      ends_on: '2027-03-31',
      points: 30,
      tiers: [
        { tier: 1, points: 10, reward, claimed: true },
        { tier: 2, points: 25, reward, claimed: false },
        { tier: 3, points: 45, reward, claimed: false },
      ],
    };
    expect(claimableTiers(season).map((t) => t.tier)).toEqual([2]);
    expect(nextTier(season)?.tier).toBe(3);
    expect(nextTier({ ...season, points: 100 })).toBeNull();
  });

  it('gives an event reward to those who added to a met goal', () => {
    const event: GlobalEvent = { id: 1, title: 'Cook-off', metric: 'meals_cooked', goal: 3, starts_on: '2027-01-04', ends_on: '2027-01-10', progress: 3, yours: 1, reward, claimed: false };
    expect(eventClaimable(event)).toBe(true);
    expect(eventClaimable({ ...event, yours: 0 })).toBe(false);
    expect(eventClaimable({ ...event, progress: 2 })).toBe(false);
    expect(eventClaimable({ ...event, claimed: true })).toBe(false);
    expect(eventRunning(event, '2027-01-10')).toBe(true);
    expect(eventRunning(event, '2027-01-11')).toBe(false);
  });

  it('lets the raid be hit once a day while the boss stands', () => {
    const raid: Raid = { id: 1, title: 'Ghost', species: 'mossling', level: 20, health: 100, remaining: 40, starts_on: '2027-01-01', ends_on: '2027-01-08', reward, your_damage: 10, hit_today: false, claimed: false };
    expect(raidHittable(raid, '2027-01-08')).toBe(true);
    expect(raidHittable({ ...raid, hit_today: true }, '2027-01-08')).toBe(false);
    expect(raidHittable(raid, '2027-01-09')).toBe(false);
    expect(raidClaimable(raid)).toBe(false);
    expect(raidClaimable({ ...raid, remaining: 0 })).toBe(true);
    expect(raidClaimable({ ...raid, remaining: 0, your_damage: 0 })).toBe(false);
  });

  it('says what a trade still needs', () => {
    expect(tradeStep(trade({}))).toBe('answer');
    expect(tradeStep(trade({ mine: true }))).toBe('cancel');
    expect(tradeStep(trade({ mine: true, status: 'done' }))).toBe('claim');
    expect(tradeStep(trade({ mine: true, status: 'declined' }))).toBe('claim');
    expect(tradeStep(trade({ mine: true, status: 'done', claimed: true }))).toBeNull();
    expect(tradeStep(trade({ status: 'done' }))).toBeNull();
    const inbox: Inbox = { gifts: [{ id: 1, from: friend, item: 'wood', count: 1, at_ms: 0 }], trades: [trade({}), trade({ mine: true })], likes_today: 0 };
    expect(inboxCount(inbox)).toBe(2);
  });

  it('names things and errors', () => {
    expect(thingTextKey('chest', 'wooden')).toBe('chest-wooden');
    expect(thingTextKey('piece', 'chair')).toBe('house-piece-chair');
    expect(thingTextKey('creature', 'mossling')).toBe('creature-mossling');
    expect(thingTextKey('item', 'wood')).toBe('world-item-wood');
    expect(onlineErrorKey('daily_limit')).toBe('online-error-daily-limit');
    expect(onlineErrorKey('something_new')).toBe('online-error-generic');
  });
});

describe('the store', () => {
  it('asks its own server, never the Hub', async () => {
    const calls: [string, string, unknown][] = [];
    const http = async <T,>(method: string, path: string, body?: unknown): Promise<T> => {
      calls.push([method, path, body]);
      return { available: true, opted_in: true, public_name: 'Ada', share_stats: false, friend_code: 'ABC' } as T;
    };
    const store = new OnlineStore(http);
    await store.join('Ada', false);
    expect(store.state?.public_name).toBe('Ada');
    await store.addFriend(' ab c ');
    await store.leaderboard('raid', 'instance');
    await store.recipes(' soup ');
    await store.copyRecipe(7, 'key-1');
    expect(calls).toEqual([
      ['PUT', '/api/online', { public_name: 'Ada', share_stats: false }],
      ['POST', '/api/online/friends', { code: 'ABC' }],
      ['GET', '/api/online/leaderboards/raid?scope=instance', undefined],
      ['GET', '/api/online/recipes?search=soup', undefined],
      ['POST', '/api/online/recipes/7/copy', { key: 'key-1', space: { kind: 'personal' } }],
    ]);
  });
});
