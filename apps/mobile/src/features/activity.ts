// Who did what (household focus): the server's log of ticked household chores, turned into
// what the Us tab shows: a bar per person, a streak and the mood of the household's pet.

export interface ActivityEntry {
  household: number;
  user: number;
  task: number;
  title: string;
  /** Seconds since 1970-01-01 UTC. */
  at: number;
}

export interface ActivityCount {
  household: number;
  user: number;
  count: number;
}

export interface ActivityResponse {
  entries: ActivityEntry[];
  counts: ActivityCount[];
  now: number;
}

export interface Bar {
  user: number;
  count: number;
  /** 0 to 1, against the busiest person. */
  share: number;
}

/** Everyone in a household with their chores, the busiest first. A person with none still has a bar. */
export function barsFor(counts: ActivityCount[], household: number, members: number[]): Bar[] {
  const mine = counts.filter((c) => c.household === household);
  const rows = members.map((user) => ({ user, count: mine.find((c) => c.user === user)?.count ?? 0 }));
  const most = Math.max(1, ...rows.map((r) => r.count));
  return rows.map((r) => ({ ...r, share: r.count / most })).sort((a, b) => b.count - a.count || a.user - b.user);
}

/** The household's chores in total over the period. */
export const total = (counts: ActivityCount[], household: number): number => counts.filter((c) => c.household === household).reduce((n, c) => n + c.count, 0);

const dayKey = (seconds: number, offsetMinutes: number): number => Math.floor((seconds - offsetMinutes * 60) / 86400);

/**
 * Days in a row with at least one chore, counted back from today. A day without one that is
 * still today does not break it: the streak ends yesterday until something is ticked.
 * `offsetMinutes` is the device's offset from UTC, east positive.
 */
export function streak(entries: ActivityEntry[], household: number, now: number, offsetMinutes: number): number {
  const days = new Set(entries.filter((e) => e.household === household).map((e) => dayKey(e.at, offsetMinutes)));
  const today = dayKey(now, offsetMinutes);
  let day = days.has(today) ? today : today - 1;
  let n = 0;
  while (days.has(day)) {
    n += 1;
    day -= 1;
  }
  return n;
}

export type Mood = 'sleepy' | 'content' | 'happy' | 'thriving';

/** How the household's pet feels: asleep with no chores this week, thriving with a long streak or many chores. */
export function petMood(week: number, streakDays: number): Mood {
  if (week === 0) return 'sleepy';
  if (streakDays >= 5 || week >= 20) return 'thriving';
  if (streakDays >= 2 || week >= 8) return 'happy';
  return 'content';
}

/** How long ago, as a number and a unit for `Intl.RelativeTimeFormat`. */
export function ago(at: number, now: number): { value: number; unit: 'minute' | 'hour' | 'day' } {
  const s = Math.max(0, now - at);
  if (s < 3600) return { value: -Math.max(1, Math.round(s / 60)), unit: 'minute' };
  if (s < 86400) return { value: -Math.round(s / 3600), unit: 'hour' };
  return { value: -Math.round(s / 86400), unit: 'day' };
}
