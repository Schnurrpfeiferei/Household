// The Add sheet's guess (#153): what a typed line most likely is, and the
// fields it carries. "12.50 pizza" is an expense, "2 milk" a shopping item, a
// web address a recipe to import (a price with cents is an expense on every tab), a long text a note; otherwise the current
// tab's kind.

import { webAddress } from './recipeImport';

export const SHEET_KINDS = ['task', 'shopping', 'expense', 'recipe', 'note'] as const;
export type SheetKind = (typeof SHEET_KINDS)[number];

/** What the Add sheet suggests on each tab before anything is typed. */
export const TAB_KIND: Record<string, SheetKind> = { today: 'task', kitchen: 'shopping', money: 'expense', world: 'task' };

/** Text longer than this, or on several lines, is a note. */
const NOTE_FROM = 80;

const AMOUNT = /^(?:[€$£]\s*)?(\d+(?:[.,]\d{1,2})?)\s*(?:[€$£]|eur|euro|euros|chf|usd|gbp)?(?:\s+|$)/i;
const TRAILING_AMOUNT = /\s+(?:[€$£]\s*)?(\d+(?:[.,]\d{1,2})?)\s*(?:[€$£]|eur|euro|euros|chf|usd|gbp)?$/i;
const MONEY_SIGN = /[€$£]|\b(eur|euro|euros|chf|usd|gbp)\b/i;
/** A price with cents ("12.50", "8,90") at the start or the end of the line. */
const CENTS = /^(?:[€$£]\s*)?\d+[.,]\d{2}(?:\s|$)|\s(?:[€$£]\s*)?\d+[.,]\d{2}$/;
const COUNT = /^(\d+(?:[.,]\d+)?)\s*(?:x\s*)?(.+)$/i;
const TRAILING_COUNT = /^(.+?)\s+(?:x\s*)?(\d+(?:[.,]\d+)?)$/i;

/** The kind of a line, given the kind the tab suggests. */
export function guessKind(text: string, fallback: SheetKind): SheetKind {
  const line = text.trim();
  if (!line) return fallback;
  if (webAddress(line.split(/\s+/)[0]) || /^https?:\/\//i.test(line)) return 'recipe';
  if (line.includes('\n') || line.length > NOTE_FROM) return 'note';
  if (MONEY_SIGN.test(line) && (AMOUNT.test(line) || TRAILING_AMOUNT.test(line))) return 'expense';
  if (CENTS.test(line)) return 'expense';
  if (fallback === 'expense' && (AMOUNT.test(line) || TRAILING_AMOUNT.test(line))) return 'expense';
  if (fallback === 'shopping') return 'shopping';
  const count = line.match(COUNT);
  if (count && count[2].trim().split(/\s+/).length <= 3 && !MONEY_SIGN.test(line)) return 'shopping';
  return fallback;
}

/** An expense line: the amount and the rest as its note. Null when no amount is in it. */
export function expenseOf(text: string): { amount: string; note: string } | null {
  const line = text.trim();
  const lead = line.match(AMOUNT);
  if (lead) return { amount: lead[1].replace(',', '.'), note: line.slice(lead[0].length).trim() };
  const tail = line.match(TRAILING_AMOUNT);
  if (tail) return { amount: tail[1].replace(',', '.'), note: line.slice(0, line.length - tail[0].length).trim() };
  return null;
}

/** A shopping line: "2 milk", "milk 2" or "milk"; the amount is empty when none was typed. */
export function shoppingOf(text: string): { name: string; amount: string } {
  const line = text.trim();
  const lead = line.match(COUNT);
  if (lead && /\D/.test(lead[2])) return { name: lead[2].trim(), amount: lead[1].replace(',', '.') };
  const tail = line.match(TRAILING_COUNT);
  if (tail) return { name: tail[1].trim(), amount: tail[2].replace(',', '.') };
  return { name: line, amount: '' };
}

/** The web address in a recipe line, or null for a title. */
export const linkOf = (text: string): string | null => {
  for (const word of text.trim().split(/\s+/)) {
    const url = webAddress(word);
    if (url) return url;
  }
  return null;
};
