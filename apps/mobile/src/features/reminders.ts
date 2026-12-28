// The evening reminder (household focus): one nudge at 18:00, and only when it has something to say.

export const EVENING_HOUR = 18;

/** The next 18:00 on the device's clock: today if it has not come yet, else tomorrow. */
export function nextEvening(now: Date): Date {
  const at = new Date(now);
  at.setHours(EVENING_HOUR, 0, 0, 0);
  if (at.getTime() <= now.getTime()) at.setDate(at.getDate() + 1);
  return at;
}

/** `YYYY-MM-DD` of a date on the device's clock. */
export function dayOf(date: Date): string {
  const p = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${p(date.getMonth() + 1)}-${p(date.getDate())}`;
}

export type Reminder = { kind: 'dinner' } | { kind: 'chores'; count: number };

/** What to say that evening: dinner first, since it needs deciding early, else the open chores, else nothing. */
export function eveningReminder(input: { dinnerPlanned: boolean; openChores: number }): Reminder | null {
  if (!input.dinnerPlanned) return { kind: 'dinner' };
  if (input.openChores > 0) return { kind: 'chores', count: input.openChores };
  return null;
}
