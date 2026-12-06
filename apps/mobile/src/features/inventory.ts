// The home inventory: what a household owns and where it is.
// Port of apps/server/src/protocol/inventory.rs and crates/core/src/inventory.rs.

import {
  Collection,
  sameSpace,
  rowId,
  type Creation,
  type Definition,
  type Entity,
  type Space,
  type Target,
} from '../offline/collection';
import { isLine, chars, tidyText } from './text';

export const MAX_FIELD_CHARS = 200;
export const MAX_NOTE_CHARS = 2000;
export const MAX_QUANTITY = 1_000_000;

export interface ItemFields {
  name: string;
  place?: string | null;
  quantity: number;
  note?: string | null;
}

export interface Item extends Entity, ItemFields {}

export interface CreateItem extends Creation, ItemFields {}

export type ItemOp = { update: ItemFields } | { delete: true };

export type Problem = 'name' | 'too-long' | 'quantity';

/** Trims every field and checks the result: the tidy fields, or what is wrong. */
export function tidy(fields: ItemFields): { fields: ItemFields } | { problem: Problem } {
  const name = fields.name.trim();
  const place = tidyText(fields.place);
  const note = tidyText(fields.note);
  if (!name || !isLine(name, MAX_FIELD_CHARS)) return { problem: 'name' };
  if (place !== null && !isLine(place, MAX_FIELD_CHARS)) return { problem: 'too-long' };
  if (note !== null && chars(note) > MAX_NOTE_CHARS) return { problem: 'too-long' };
  if (!Number.isInteger(fields.quantity) || fields.quantity < 1 || fields.quantity > MAX_QUANTITY) {
    return { problem: 'quantity' };
  }
  return { fields: { name, place, quantity: fields.quantity, note } };
}

/** Whether every word of `query` is in the name, place or note, ignoring case. */
export function matches(fields: ItemFields, query: string): boolean {
  const haystack = [fields.name, fields.place, fields.note]
    .filter((part): part is string => !!part)
    .join('\n')
    .toLowerCase();
  return query
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => haystack.includes(word.toLowerCase()));
}

const definition: Definition<Item, CreateItem, ItemOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (item, op) => ('update' in op ? { ...item, ...op.update } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/items', body: create }),
  opRequest: (op, id) =>
    'update' in op
      ? { method: 'PUT', path: `/api/items/${id}`, body: op.update }
      : { method: 'DELETE', path: `/api/items/${id}` },
};

export interface Row {
  id: string;
  name: string;
  place: string | null;
  quantity: number;
  note: string | null;
  waiting: boolean;
}

export class Inventory extends Collection<Item, CreateItem, ItemOp> {
  constructor() {
    super(definition);
  }

  add(space: Space, fields: ItemFields, key: string): Problem | null {
    const result = tidy(fields);
    if ('problem' in result) return result.problem;
    this.create({ key, space, ...result.fields });
    return null;
  }

  edit(target: Target, fields: ItemFields): Problem | null {
    const result = tidy(fields);
    if ('problem' in result) return result.problem;
    this.change(target, { update: result.fields });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The rows of `space` that match `query`, by name, and how many there are without the query. */
  rows(space: Space, query: string, showWaiting: boolean): { rows: Row[]; total: number } {
    const home = this.entries().filter((e) => sameSpace(e.data.space, space));
    const found = home.filter((e) => matches(e.data, query));
    found.sort((a, b) => {
      const byName = a.data.name.toLowerCase().localeCompare(b.data.name.toLowerCase());
      return byName !== 0 ? byName : a.order - b.order;
    });
    return {
      total: home.length,
      rows: found.map((e) => ({
        id: rowId(e.target),
        name: e.data.name,
        place: e.data.place ?? null,
        quantity: e.data.quantity,
        note: e.data.note ?? null,
        waiting: showWaiting && e.waiting,
      })),
    };
  }
}
