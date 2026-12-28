// Today as one day line (#152): tasks, recurring tasks, meals, bills and
// calendar entries of a day in Morning, Afternoon and Evening. None of these
// has a clock time on the server, so an item's part of the day is its meal slot
// for meals, or where the person moved it on this device, or Morning.

import type { RowKind } from '../ui/design';

export const PARTS = ['morning', 'afternoon', 'evening'] as const;
export type Part = (typeof PARTS)[number];

export interface TimelineItem {
  /** `kind:row`, unique on a day; the key of its place on this device. */
  key: string;
  kind: RowKind;
  /** The row id in its collection. */
  row: string;
  title: string;
  day: string;
  part: Part;
  done: boolean;
  /** Due before the day shown (only on today). */
  late: boolean;
  /** Days late, for recurring tasks and bills. */
  lateDays: number;
  /** Meals: the slot. */
  slot?: string;
  /** Meals: the recipe row and servings. */
  recipe?: string;
  servings?: number;
  /** Bills: the amount in cents. */
  amount?: number;
  /** Where it belongs; null for the personal space. */
  household: number | null;
  waiting: boolean;
}

/** Where a meal slot falls in the day. */
export const PART_OF_SLOT: Record<string, Part> = { breakfast: 'morning', midday: 'afternoon', afternoon: 'afternoon' };

/** The order of kinds inside a part of the day. */
const KIND_ORDER: RowKind[] = ['event', 'meal', 'routine', 'task', 'bill'];
const SLOT_ORDER = ['breakfast', 'midday', 'afternoon'];

/** Places the person chose, by item key. */
export type Placements = Record<string, Part>;

export interface DayInput {
  /** Open tasks of a household without a due day show on today. */
  undatedHousehold?: boolean;
  tasks: { row: string; title: string; due: string | null; done: boolean; household: number | null; waiting: boolean }[];
  routines: { row: string; title: string; due: string | null; lateDays: number; household: number | null; waiting: boolean }[];
  meals: { row: string; title: string; day: string; slot: string; recipe: string; servings: number; household: number | null; waiting: boolean }[];
  bills: { row: string; name: string; due: string; amount: number; household: number | null; waiting: boolean }[];
  events: { row: string; title: string; day: string; household: number | null; waiting: boolean }[];
}

/**
 * The items of `day`, in time order: by part of the day, then by kind and slot.
 * On today, open tasks and bills from earlier days and due recurring tasks are
 * included and marked late. A task ticked today stays on the line, ticked, until
 * the day ends, so it can be taken back.
 */
export function buildDay(input: DayInput, day: string, today: string, placements: Placements, doneToday: Set<string> = new Set()): TimelineItem[] {
  const isToday = day === today;
  const items: TimelineItem[] = [];
  const place = (key: string, fallback: Part): Part => placements[key] ?? fallback;

  for (const t of input.tasks) {
    const key = `task:${t.row}`;
    const shownDone = t.done && doneToday.has(key);
    if (!t.due) {
      // The household's open chores without a day belong to today: they are the shared list (household focus).
      if (isToday && input.undatedHousehold && t.household !== null && !t.done) items.push(task(t, key, place(key, 'morning'), day, false));
      else if (isToday && shownDone) items.push(task(t, key, place(key, 'morning'), day, false));
      continue;
    }
    if (t.done && !shownDone) continue;
    const onDay = t.due === day || (isToday && t.due < today);
    if (onDay) items.push(task(t, key, place(key, 'morning'), day, isToday && t.due < today && !t.done));
  }
  for (const r of input.routines) {
    const key = `routine:${r.row}`;
    const due = r.due ?? today;
    const onDay = isToday ? due <= today || doneToday.has(key) : due === day;
    if (!onDay) continue;
    items.push({ key, kind: 'routine', row: r.row, title: r.title, day, part: place(key, 'morning'), done: doneToday.has(key), late: isToday && r.lateDays > 0, lateDays: r.lateDays, household: r.household, waiting: r.waiting });
  }
  for (const m of input.meals) {
    if (m.day !== day) continue;
    const key = `meal:${m.row}`;
    items.push({ key, kind: 'meal', row: m.row, title: m.title, day, part: place(key, PART_OF_SLOT[m.slot] ?? 'afternoon'), done: false, late: false, lateDays: 0, slot: m.slot, recipe: m.recipe, servings: m.servings, household: m.household, waiting: m.waiting });
  }
  for (const b of input.bills) {
    const onDay = b.due === day || (isToday && b.due < today);
    if (!onDay) continue;
    const key = `bill:${b.row}`;
    items.push({ key, kind: 'bill', row: b.row, title: b.name, day, part: place(key, 'morning'), done: false, late: b.due < day, lateDays: 0, amount: b.amount, household: b.household, waiting: b.waiting });
  }
  for (const e of input.events) {
    if (e.day !== day) continue;
    const key = `event:${e.row}`;
    items.push({ key, kind: 'event', row: e.row, title: e.title, day, part: place(key, 'morning'), done: false, late: false, lateDays: 0, household: e.household, waiting: e.waiting });
  }

  return items.sort(
    (a, b) =>
      PARTS.indexOf(a.part) - PARTS.indexOf(b.part) ||
      KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind) ||
      SLOT_ORDER.indexOf(a.slot ?? '') - SLOT_ORDER.indexOf(b.slot ?? '') ||
      Number(a.done) - Number(b.done) ||
      a.title.localeCompare(b.title),
  );
}

function task(t: DayInput['tasks'][number], key: string, part: Part, day: string, late: boolean): TimelineItem {
  return { key, kind: 'task', row: t.row, title: t.title, day, part, done: t.done, late, lateDays: 0, household: t.household, waiting: t.waiting };
}

/** The items of one part of the day. */
export const inPart = (items: TimelineItem[], part: Part): TimelineItem[] => items.filter((i) => i.part === part);

/** The part of the day a clock hour falls in: before 12, before 17, later. */
export const partOfHour = (hour: number): Part => (hour < 12 ? 'morning' : hour < 17 ? 'afternoon' : 'evening');

/** Moves an item to another part of the day; returns the new placements. */
export function moveTo(placements: Placements, key: string, part: Part): Placements {
  return { ...placements, [key]: part };
}
