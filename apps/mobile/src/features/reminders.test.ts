import { describe, expect, it } from 'vitest';

import { dayOf, eveningReminder, nextEvening } from './reminders';

describe('the evening reminder', () => {
  it('is at 18:00 today before that, tomorrow after', () => {
    expect(nextEvening(new Date(2026, 11, 28, 9, 30))).toEqual(new Date(2026, 11, 28, 18, 0));
    expect(nextEvening(new Date(2026, 11, 28, 18, 0))).toEqual(new Date(2026, 11, 29, 18, 0));
    expect(nextEvening(new Date(2026, 11, 31, 20, 0))).toEqual(new Date(2027, 0, 1, 18, 0));
  });

  it('names the day on the device clock', () => {
    expect(dayOf(new Date(2026, 0, 5, 23, 59))).toBe('2026-01-05');
  });

  it('asks about dinner first, then the chores, and is silent when all is well', () => {
    expect(eveningReminder({ dinnerPlanned: false, openChores: 3 })).toEqual({ kind: 'dinner' });
    expect(eveningReminder({ dinnerPlanned: true, openChores: 3 })).toEqual({ kind: 'chores', count: 3 });
    expect(eveningReminder({ dinnerPlanned: true, openChores: 0 })).toBeNull();
  });
});
