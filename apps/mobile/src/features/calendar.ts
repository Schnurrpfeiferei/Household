// The shared calendar. Port of apps/server/src/protocol/calendar.rs and
// crates/core/src/calendar.rs.

import { addDays, endOfMonth, format, getDay, parse, startOfMonth } from 'date-fns';

import {
  Collection,
  rowId,
  type Creation,
  type Definition,
  type Entity,
  type Space,
  type Target,
} from '../offline/collection';
import { chars, hasControl, isDay } from './text';

export const MAX_TITLE_CHARS = 200;
export const MAX_MARKERS = 3;

/** The colours of an entry, named for the part of the app they belong to. */
export const entryColors = ['recipes', 'cooking', 'money', 'home'] as const;
export type EntryColor = (typeof entryColors)[number];

export interface EntryFields {
  title: string;
  color: string;
  /** `YYYY-MM-DD`. */
  day: string;
}

export interface CalendarEntry extends Entity, EntryFields {
  owner: number;
}

export interface CreateEntry extends Creation, EntryFields {}

export type EntryOp = { update: EntryFields } | { delete: true };

export type Refusal = 'title' | 'color' | 'day';

export function check(fields: EntryFields): { fields: EntryFields } | { refusal: Refusal } {
  const title = fields.title.trim();
  if (chars(title) < 1 || chars(title) > MAX_TITLE_CHARS || hasControl(title)) return { refusal: 'title' };
  if (!(entryColors as readonly string[]).includes(fields.color)) return { refusal: 'color' };
  if (!isDay(fields.day)) return { refusal: 'day' };
  return { fields: { title, color: fields.color, day: fields.day } };
}

const definition: Definition<CalendarEntry, CreateEntry, EntryOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0, owner: 0 }),
  apply: (entry, op) => ('update' in op ? { ...entry, ...op.update } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/calendar', body: create }),
  opRequest: (op, id) =>
    'update' in op
      ? { method: 'PUT', path: `/api/calendar/${id}`, body: op.update }
      : { method: 'DELETE', path: `/api/calendar/${id}` },
};

export interface EntryRow {
  id: string;
  entry: CalendarEntry;
  waiting: boolean;
}

export interface DayCell {
  day: string;
  number: number;
  inMonth: boolean;
  today: boolean;
  /** The colours of the first entries. */
  markers: string[];
  more: number;
  count: number;
}

const DAY = 'yyyy-MM-dd';

export class Calendar extends Collection<CalendarEntry, CreateEntry, EntryOp> {
  constructor() {
    super(definition);
  }

  add(space: Space, fields: EntryFields, key: string): Refusal | null {
    const result = check(fields);
    if ('refusal' in result) return result.refusal;
    this.create({ key, space, ...result.fields });
    return null;
  }

  edit(target: Target, fields: EntryFields): Refusal | null {
    const result = check(fields);
    if ('refusal' in result) return result.refusal;
    this.change(target, { update: result.fields });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The entries on a day, oldest first. */
  on(day: string, showWaiting: boolean): EntryRow[] {
    return this.entries()
      .filter((e) => e.data.day === day)
      .sort((a, b) => a.order - b.order || a.data.title.localeCompare(b.data.title))
      .map((e) => ({ id: rowId(e.target), entry: e.data, waiting: showWaiting && e.waiting }));
  }

  /** The weeks of a month, Monday first, from the Monday on or before its first day. */
  month(first: string, today: string, weekStart = 0): DayCell[] {
    const start = startOfMonth(parse(first, DAY, new Date(0)));
    // `weekStart` is the first day of the week, 0 for Monday to 6 for Sunday.
    const lead = (((getDay(start) + 6) % 7) - weekStart + 7) % 7;
    const rows = Math.ceil((lead + endOfMonth(start).getDate()) / 7);
    const byDay = new Map<string, EntryRow[]>();
    for (const e of this.entries()) {
      const list = byDay.get(e.data.day) ?? [];
      list.push({ id: rowId(e.target), entry: e.data, waiting: e.waiting });
      byDay.set(e.data.day, list);
    }
    return Array.from({ length: rows * 7 }, (_, i) => {
      const date = addDays(start, i - lead);
      const day = format(date, DAY);
      const entries = byDay.get(day) ?? [];
      return {
        day,
        number: date.getDate(),
        inMonth: date.getMonth() === start.getMonth(),
        today: day === today,
        markers: entries.slice(0, MAX_MARKERS).map((r) => r.entry.color),
        more: Math.max(0, entries.length - MAX_MARKERS),
        count: entries.length,
      };
    });
  }
}
