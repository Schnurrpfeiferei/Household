// Fills the empty slots of a meal plan from saved recipes. Plain code, no AI:
// the same input always gives the same plan.

import { SLOTS, type MealRow, type Slot } from './meals';
import { plusDays } from './text';

/** How a day's calories are split over the slots. */
export const SLOT_SHARE: Record<Slot, number> = { breakfast: 0.3, midday: 0.4, afternoon: 0.3 };
/** A recipe fits when its calories per serving are within this fraction of the slot's share. */
export const FIT = 0.35;
export const MAX_WEEKS = 4;

export interface Candidate {
  /** The row id of the recipe in `Recipes`. */
  row: string;
  title: string;
  tags: string[];
  /** Per serving; null when the recipe has none. */
  calories: number | null;
  /** Prepare plus cook; null when neither is known. */
  minutes: number | null;
}

export interface Goals {
  /** Calories per person and day. */
  calories: number | null;
  /** A diet tag every recipe must carry, e.g. `vegetarian`. */
  diet: string | null;
  maxMinutes: number | null;
  weeks: number;
  servings: number;
  mode: 'keep' | 'replace';
}

export interface Skips {
  days: string[];
  /** `day|slot` */
  meals: string[];
  /** Servings for a day that differ from the default. */
  servings: Record<string, number>;
}

/** Only missing data is reported; a recipe that simply does not match a goal is not offered. */
export type SkipReason = 'no-calories' | 'no-time';
export type GapReason = 'no-fit' | 'no-recipes';

export interface AutoPlan {
  place: { day: string; slot: Slot; recipe: string; servings: number }[];
  /** Existing meals to remove first (replace mode only). */
  clear: string[];
  unfilled: { day: string; slot: Slot; reason: GapReason }[];
  /** Recipes left out because the goals need data they lack. */
  skipped: { recipe: string; title: string; reason: SkipReason }[];
}

export const slotKey = (day: string, slot: string) => `${day}|${slot}`;

/** The days a plan covers, from `start`. */
export const planDays = (start: string, weeks: number): string[] =>
  Array.from({ length: Math.min(Math.max(Math.trunc(weeks) || 1, 1), MAX_WEEKS) * 7 }, (_, i) => plusDays(start, i));

const mealTags = (tags: string[]) => tags.filter((t) => (SLOTS as readonly string[]).includes(t) || t === 'snack');

/** Which recipes can be planned at all under these goals, and which are left out and why. */
export function eligible(candidates: Candidate[], goals: Goals): { usable: Candidate[]; skipped: AutoPlan['skipped'] } {
  const usable: Candidate[] = [];
  const skipped: AutoPlan['skipped'] = [];
  for (const c of candidates) {
    let reason: SkipReason | null = null;
    // Snacks are never planned, and a diet is a tag the recipe must carry.
    if (c.tags.includes('snack') || (goals.diet && !c.tags.includes(goals.diet))) continue;
    if (goals.calories !== null && c.calories === null) reason = 'no-calories';
    else if (goals.maxMinutes !== null && c.minutes === null) reason = 'no-time';
    if (reason) skipped.push({ recipe: c.row, title: c.title, reason });
    // Too slow is not missing data: it is simply not offered.
    else if (goals.maxMinutes === null || (c.minutes ?? 0) <= goals.maxMinutes) usable.push(c);
  }
  return { usable, skipped };
}

/**
 * Fills a plan from `start` over `goals.weeks` weeks. `existing` are the meals
 * already in the plan; with `keep` they stay and their slots are not touched,
 * with `replace` those in the range (and not skipped) are cleared first.
 * A recipe is never planned twice a day; ties go to the least used recipe.
 */
export function autoPlan(candidates: Candidate[], existing: MealRow[], start: string, goals: Goals, skips: Skips): AutoPlan {
  const { usable, skipped } = eligible(candidates, goals);
  const days = planDays(start, goals.weeks);
  const inRange = new Set(days);
  const skipDay = new Set(skips.days);
  const skipMeal = new Set(skips.meals);
  const skippedSlot = (day: string, slot: string) => skipDay.has(day) || skipMeal.has(slotKey(day, slot));

  const clear = goals.mode === 'replace' ? existing.filter((m) => inRange.has(m.day) && !skippedSlot(m.day, m.slot)).map((m) => m.id) : [];
  const cleared = new Set(clear);
  const kept = existing.filter((m) => !cleared.has(m.id));
  const taken = new Set(kept.map((m) => slotKey(m.day, m.slot)));

  const used = new Map<string, number>();
  for (const m of kept) used.set(m.recipe, (used.get(m.recipe) ?? 0) + 1);

  const plan: AutoPlan = { place: [], clear, unfilled: [], skipped };
  for (const day of days) {
    if (skipDay.has(day)) continue;
    const today = new Set(kept.filter((m) => m.day === day).map((m) => m.recipe));
    const servings = skips.servings[day] ?? goals.servings;
    for (const slot of SLOTS) {
      if (skipMeal.has(slotKey(day, slot)) || taken.has(slotKey(day, slot))) continue;
      const share = goals.calories === null ? null : goals.calories * SLOT_SHARE[slot];
      const ranked = usable
        .filter((c) => !today.has(c.row))
        .filter((c) => {
          const tags = mealTags(c.tags);
          return tags.length === 0 || tags.includes(slot);
        })
        .map((c) => ({ c, distance: share === null ? 0 : Math.abs((c.calories ?? 0) - share) }))
        .filter((x) => share === null || x.distance <= FIT * share)
        .sort((a, b) => a.distance - b.distance || (used.get(a.c.row) ?? 0) - (used.get(b.c.row) ?? 0) || a.c.title.toLowerCase().localeCompare(b.c.title.toLowerCase()) || a.c.row.localeCompare(b.c.row));
      const pick = ranked[0]?.c;
      if (!pick) {
        plan.unfilled.push({ day, slot, reason: usable.length === 0 ? 'no-recipes' : 'no-fit' });
        continue;
      }
      plan.place.push({ day, slot, recipe: pick.row, servings });
      used.set(pick.row, (used.get(pick.row) ?? 0) + 1);
      today.add(pick.row);
    }
  }
  return plan;
}

/** The recipes of a space as planner candidates. */
export function candidatesOf(recipes: { id: string; recipe: { title: string; tags: string[]; nutrition?: { calories?: number | null } | null; prep_minutes?: number | null; cook_minutes?: number | null } }[]): Candidate[] {
  return recipes.map(({ id, recipe: r }) => ({
    row: id,
    title: r.title,
    tags: r.tags,
    calories: r.nutrition?.calories ?? null,
    minutes: r.prep_minutes == null && r.cook_minutes == null ? null : (r.prep_minutes ?? 0) + (r.cook_minutes ?? 0),
  }));
}

/** Reads a whole number from a text field; null when empty, NaN-safe `undefined` when it is not one. */
export function wholeNumber(text: string, min: number, max: number): number | null | undefined {
  const t = text.trim();
  if (!t) return null;
  const n = Number(t);
  return Number.isInteger(n) && n >= min && n <= max ? n : undefined;
}
