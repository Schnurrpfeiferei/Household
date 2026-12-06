// Cooking mode: the steps one at a time, times found in the text, and timers.
// Everything here is plain logic; the screen only draws it.

import type { RecipeFields } from './recipes';

// --- Times in a step ---

export interface FoundTime {
  /** Where the text of the time starts and ends in the step. */
  start: number;
  end: number;
  seconds: number;
}

const UNIT_SECONDS: [RegExp, number][] = [
  // hours: hour, hr, h, Stunde(n), Std, hora(s), heure(s), ora, ore
  [/^(?:hours?|hrs?|h|stunden?|std|horas?|heures?|ora|ore)$/i, 3600],
  // minutes: minute(s), min, Minute(n), minuto(s), minuti
  [/^(?:minutes?|mins?|minuten?|minutos?|minuti|minuto)$/i, 60],
  // seconds: second(s), sec, Sekunde(n), segundo(s), seconde(s), secondo, secondi
  [/^(?:seconds?|secs?|sekunden?|sek|segundos?|secondes?|secondi|secondo)$/i, 1],
];

const FRACTIONS: Record<string, number> = { '½': 0.5, '¼': 0.25, '¾': 0.75, '⅓': 1 / 3, '⅔': 2 / 3 };

const NUMBER = String.raw`(?:\d+(?:[.,]\d+)?\s*[½¼¾⅓⅔]?|\d+\s*\/\s*\d+|[½¼¾⅓⅔])`;
const WORD = String.raw`[A-Za-zÀ-ÿ]+`;
// number, optional range end, unit
const PART = new RegExp(String.raw`(${NUMBER})(?:\s*(?:-|–|to|bis|a|à|à|ou|or|oder|o)\s*(${NUMBER}))?\s*(${WORD})`, 'giu');
const GLUE = /^(?:\s*(?:,|and|und|y|et|e|&)?\s*)$/i;

function number(text: string): number | null {
  const t = text.trim();
  const lone = FRACTIONS[t];
  if (lone !== undefined) return lone;
  const slash = /^(\d+)\s*\/\s*(\d+)$/.exec(t);
  if (slash) return Number(slash[2]) === 0 ? null : Number(slash[1]) / Number(slash[2]);
  const mixed = /^(\d+)\s*([½¼¾⅓⅔])$/.exec(t);
  if (mixed) return Number(mixed[1]) + FRACTIONS[mixed[2]];
  const plain = Number(t.replace(',', '.'));
  return Number.isFinite(plain) ? plain : null;
}

/** The times in a step: "Bake 30 minutes" is 1800 s, "1 hour 30 minutes" 5400 s. A range such as "20-25 minutes" gives its lower end. */
export function findTimes(text: string): FoundTime[] {
  const parts: FoundTime[] = [];
  for (const m of text.matchAll(PART)) {
    const unit = UNIT_SECONDS.find(([re]) => re.test(m[3]));
    const value = number(m[1]);
    if (!unit || value === null || value <= 0) continue;
    parts.push({ start: m.index, end: m.index + m[0].length, seconds: Math.round(value * unit[1]) });
  }
  // "1 hour 30 minutes" is one time: parts only separated by glue are added up.
  const times: FoundTime[] = [];
  for (const part of parts) {
    const last = times[times.length - 1];
    if (last && GLUE.test(text.slice(last.end, part.start))) {
      last.end = part.end;
      last.seconds += part.seconds;
    } else times.push({ ...part });
  }
  return times;
}

// --- Highlighting ---

export type Kind = 'plain' | 'time' | 'amount' | 'ingredient';
export interface Piece {
  text: string;
  kind: Kind;
  /** For a time, the seconds a timer would run. */
  seconds?: number;
}

const AMOUNT = new RegExp(
  String.raw`${NUMBER}\s*(?:kg|g|mg|ml|cl|dl|l|oz|lbs?|cups?|tbsp|tsp|el|tl|cs|cc|c\.s\.|c\.c\.)(?![A-Za-zÀ-ÿ])`,
  'giu',
);

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** A step cut into pieces; times first, then amounts, then the ingredient names, none inside another. */
export function highlight(text: string, ingredients: string[]): Piece[] {
  const marks: { start: number; end: number; kind: Kind; seconds?: number }[] = [];
  const free = (s: number, e: number) => marks.every((m) => e <= m.start || s >= m.end);
  for (const t of findTimes(text)) marks.push({ start: t.start, end: t.end, kind: 'time', seconds: t.seconds });
  for (const m of text.matchAll(AMOUNT)) if (free(m.index, m.index + m[0].length)) marks.push({ start: m.index, end: m.index + m[0].length, kind: 'amount' });
  const names = [...new Set(ingredients.map((n) => n.trim()).filter((n) => n.length >= 3))].sort((a, b) => b.length - a.length);
  if (names.length) {
    const re = new RegExp(String.raw`(?<![A-Za-zÀ-ÿ])(?:${names.map(escape).join('|')})(?![A-Za-zÀ-ÿ])`, 'giu');
    for (const m of text.matchAll(re)) if (free(m.index, m.index + m[0].length)) marks.push({ start: m.index, end: m.index + m[0].length, kind: 'ingredient' });
  }
  marks.sort((a, b) => a.start - b.start);
  const pieces: Piece[] = [];
  let at = 0;
  for (const m of marks) {
    if (m.start > at) pieces.push({ text: text.slice(at, m.start), kind: 'plain' });
    pieces.push({ text: text.slice(m.start, m.end), kind: m.kind, seconds: m.seconds });
    at = m.end;
  }
  if (at < text.length) pieces.push({ text: text.slice(at), kind: 'plain' });
  return pieces;
}

// --- The steps ---

export interface CookStep {
  section: string | null;
  number: number;
  text: string;
}

/** Every step of the recipe in order, with the name of its section. */
export function cookSteps(recipe: RecipeFields): CookStep[] {
  const out: CookStep[] = [];
  for (const g of recipe.step_groups) for (const text of g.steps) out.push({ section: g.name || null, number: out.length + 1, text });
  return out;
}

export const ingredientNames = (recipe: RecipeFields): string[] => recipe.ingredient_groups.flatMap((g) => g.ingredients.map((i) => i.name));

// --- Timers ---
// A timer stores the moment it ends, not what is left, so it is right after
// the app was in the background or the person moved between steps.

export interface Timer {
  id: string;
  label: string;
  seconds: number;
  endsAt: number;
  /** Set when the person has seen that it finished. */
  dismissed?: boolean;
}

export const startTimer = (id: string, label: string, seconds: number, now: number): Timer => ({ id, label, seconds, endsAt: now + seconds * 1000 });
export const remaining = (t: Timer, now: number): number => Math.max(0, Math.ceil((t.endsAt - now) / 1000));
export const finished = (t: Timer, now: number): boolean => remaining(t, now) === 0;

/** 90 minutes as 1:30:00, 45 seconds as 0:45. */
export function clock(total: number): string {
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const two = (n: number) => String(n).padStart(2, '0');
  return h > 0 ? `${h}:${two(m)}:${two(s)}` : `${m}:${two(s)}`;
}
