// Checks shared by the features. The server runs the same rules, so a client
// and the server agree on what is accepted.

import { addDays, differenceInCalendarDays, format, isValid, parse } from 'date-fns';

/** Trimmed text, or null when nothing is left. */
export const tidyText = (value: string | null | undefined): string | null => {
  const trimmed = value?.trim();
  return trimmed ? trimmed : null;
};

export const chars = (text: string): number => [...text].length;

export const hasControl = (text: string): boolean => /[\u0000-\u001f\u007f-\u009f]/.test(text);

/** A single line of at most `max` characters, without control characters. */
export const isLine = (text: string, max: number): boolean => chars(text) <= max && !hasControl(text);

const DAY = 'yyyy-MM-dd';

/** `YYYY-MM-DD`, a real calendar day. */
export function isDay(text: string): boolean {
  return /^\d{4}-\d{2}-\d{2}$/.test(text) && isValid(parse(text, DAY, new Date(0)));
}

const toDate = (day: string) => parse(day, DAY, new Date(0));

/** Today on this device, as `YYYY-MM-DD`. */
export const today = (now: Date = new Date()): string => format(now, DAY);

export const plusDays = (day: string, days: number): string => format(addDays(toDate(day), days), DAY);

/** Whole calendar days from `from` to `to`; negative when `to` is earlier. */
export const daysBetween = (from: string, to: string): number =>
  differenceInCalendarDays(toDate(to), toDate(from));

/** A day written for a locale, like "Mar 5, 2026". */
export function formatDay(day: string, locale: string): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: 'medium' }).format(toDate(day));
}
