import { describe, expect, it } from 'vitest';

import { ago, barsFor, petMood, streak, total, type ActivityEntry } from './activity';

const DAY = 86400;
const entry = (at: number, household = 1, user = 1): ActivityEntry => ({ household, user, task: 1, title: 'Bins', at });

describe('who did what', () => {
  it('gives everyone a bar, the busiest first, scaled to the busiest', () => {
    const counts = [
      { household: 1, user: 2, count: 4 },
      { household: 1, user: 1, count: 2 },
      { household: 9, user: 3, count: 50 },
    ];
    const bars = barsFor(counts, 1, [1, 2, 3]);
    expect(bars.map((b) => b.user)).toEqual([2, 1, 3]);
    expect(bars.map((b) => b.share)).toEqual([1, 0.5, 0]);
    expect(total(counts, 1)).toBe(6);
  });

  it('counts days in a row, and today without a chore does not break it', () => {
    const now = 10 * DAY + 3600;
    expect(streak([entry(10 * DAY), entry(9 * DAY), entry(8 * DAY), entry(5 * DAY)], 1, now, 0)).toBe(3);
    expect(streak([entry(9 * DAY), entry(8 * DAY)], 1, now, 0)).toBe(2);
    expect(streak([entry(7 * DAY)], 1, now, 0)).toBe(0);
    expect(streak([entry(10 * DAY, 2)], 1, now, 0)).toBe(0);
  });

  it('counts days by the device clock', () => {
    // 23:30 UTC on day 9 is already day 10 in UTC+1.
    const at = 9 * DAY + 23.5 * 3600;
    expect(streak([entry(at)], 1, 10 * DAY + 100, 60)).toBe(1);
    expect(streak([entry(at)], 1, 10 * DAY + 100, 0)).toBe(1);
    expect(streak([entry(at), entry(8 * DAY + 12 * 3600)], 1, 10 * DAY + 100, 60)).toBe(2);
  });

  it('moves the pet from sleepy to thriving', () => {
    expect(petMood(0, 0)).toBe('sleepy');
    expect(petMood(3, 1)).toBe('content');
    expect(petMood(3, 2)).toBe('happy');
    expect(petMood(8, 0)).toBe('happy');
    expect(petMood(3, 5)).toBe('thriving');
    expect(petMood(20, 0)).toBe('thriving');
  });

  it('says how long ago', () => {
    expect(ago(1000, 1010)).toEqual({ value: -1, unit: 'minute' });
    expect(ago(0, 7200)).toEqual({ value: -2, unit: 'hour' });
    expect(ago(0, 3 * DAY)).toEqual({ value: -3, unit: 'day' });
  });
});
