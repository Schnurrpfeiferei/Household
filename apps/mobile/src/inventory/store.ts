// The home inventory, which works without a connection: what this device
// knows, a queue of changes the server has not seen, and the rules that turn
// both into rows. No I/O happens here. Port of crates/core/src/inventory.rs.
//
// An item deleted on the server stays there as an empty record, so a device
// that was offline learns of it; here it is kept and never shown.

export type Space = { kind: 'personal' } | { kind: 'household'; id: number };

export interface ItemFields {
  name: string;
  place?: string | null;
  quantity: number;
  note?: string | null;
}

/** An item as the server sends it. */
export interface Item extends ItemFields {
  id: number;
  space: Space;
  deleted?: boolean;
  version: number;
}

export interface CreateItem extends ItemFields {
  key: string;
  space: Space;
}

export interface ItemsResponse {
  items: Item[];
  head: number;
}

export const MAX_FIELD_CHARS = 200;
export const MAX_NOTE_CHARS = 2000;
export const MAX_QUANTITY = 1_000_000;

export type Problem = 'name' | 'too-long' | 'quantity';

/** Which item a change is about. */
export type Target = { server: number } | { local: string };

type Change =
  | { create: CreateItem }
  | { update: { target: Target; fields: ItemFields } }
  | { delete: { target: Target } };

/** What to send next. */
export type Request =
  | { create: CreateItem }
  | { update: { item: number; fields: ItemFields } }
  | { delete: { item: number } };

export interface Row {
  /** Stable id of the row: `s<server id>` or `l<key>`. */
  id: string;
  name: string;
  place: string | null;
  quantity: number;
  note: string | null;
  /** The change has not reached the server yet. */
  waiting: boolean;
}

interface State {
  user: number | null;
  server: Record<number, Item>;
  queue: Change[];
  since: number;
  households: number[];
  aliases: Record<string, number>;
}

export const sameSpace = (a: Space, b: Space): boolean =>
  a.kind === b.kind && (a.kind === 'personal' || a.id === (b as { id: number }).id);

const tidyText = (value: string | null | undefined): string | null => {
  const trimmed = value?.trim();
  return trimmed ? trimmed : null;
};

const hasControl = (text: string) => /[\u0000-\u001f\u007f-\u009f]/.test(text);
const chars = (text: string) => [...text].length;

/**
 * Trims every field, turns white space into no value, and checks the result.
 * Returns the tidy fields, or what is wrong. The server runs the same rules.
 */
export function tidy(fields: ItemFields): { fields: ItemFields } | { problem: Problem } {
  const name = fields.name.trim();
  const place = tidyText(fields.place);
  const note = tidyText(fields.note);
  const lineOk = (text: string) => chars(text) <= MAX_FIELD_CHARS && !hasControl(text);
  if (!name || !lineOk(name)) return { problem: 'name' };
  if (place !== null && !lineOk(place)) return { problem: 'too-long' };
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

const emptyState = (user: number | null): State => ({
  user,
  server: {},
  queue: [],
  since: 0,
  households: [],
  aliases: {},
});

export class Inventory {
  private state: State;

  constructor(state?: State) {
    this.state = state ?? emptyState(null);
  }

  /** What to save on the device. */
  snapshot(): State {
    return this.state;
  }

  get since(): number {
    return this.state.since;
  }

  /** How many changes wait to be sent. */
  get queued(): number {
    return this.state.queue.length;
  }

  /** Starts afresh unless these are `user`'s items. */
  belongTo(user: number): void {
    if (this.state.user !== user) this.state = emptyState(user);
  }

  add(space: Space, fields: ItemFields, key: string): Problem | null {
    const result = tidy(fields);
    if ('problem' in result) return result.problem;
    this.state.queue.push({ create: { key, space, ...result.fields } });
    return null;
  }

  edit(target: Target, fields: ItemFields): Problem | null {
    const result = tidy(fields);
    if ('problem' in result) return result.problem;
    this.state.queue.push({ update: { target: this.resolve(target), fields: result.fields } });
    return null;
  }

  delete(target: Target): void {
    this.state.queue.push({ delete: { target: this.resolve(target) } });
  }

  /** The item a row stands for, if it is still there. */
  target(rowId: string): Target | null {
    const parsed = parseTarget(rowId);
    if (!parsed) return null;
    const target = this.resolve(parsed);
    return this.entries().some((e) => sameTarget(e.target, target)) ? target : null;
  }

  private resolve(target: Target): Target {
    if ('local' in target) {
      const id = this.state.aliases[target.local];
      if (id !== undefined) return { server: id };
    }
    return target;
  }

  /**
   * The change to send next, or `null` with an empty queue. A change to an
   * item that was never created, because the server refused it, is dropped.
   */
  nextRequest(): Request | null {
    for (;;) {
      const change = this.state.queue[0];
      if (!change) return null;
      if ('create' in change) return { create: change.create };
      const { target } = 'update' in change ? change.update : change.delete;
      const resolved = this.resolve(target);
      if ('local' in resolved) {
        this.state.queue.shift();
        continue;
      }
      return 'update' in change
        ? { update: { item: resolved.server, fields: change.update.fields } }
        : { delete: { item: resolved.server } };
    }
  }

  /** The server took the first change in the queue and answered with the item. */
  sent(item: Item): void {
    const first = this.state.queue[0];
    if (first && 'create' in first) this.state.aliases[first.create.key] = item.id;
    this.state.queue.shift();
    this.merge(item);
  }

  /** The server refused the first change for good. */
  refused(): void {
    this.state.queue.shift();
  }

  /** Takes an item from the server if it is newer than ours. */
  merge(item: Item): void {
    const known = this.state.server[item.id];
    if (!known || known.version < item.version) this.state.server[item.id] = item;
  }

  fetched(response: ItemsResponse): void {
    response.items.forEach((item) => this.merge(item));
    this.state.since = Math.max(this.state.since, response.head);
  }

  /**
   * Forgets what belongs to households this person is no longer in. Returns
   * true when one was joined, so that everything has to be fetched again.
   */
  householdsAre(ids: number[]): boolean {
    const now = new Set(ids);
    const before = new Set(this.state.households);
    if (now.size === before.size && [...now].every((id) => before.has(id))) return false;
    const gone = (space: Space) => space.kind === 'household' && !now.has(space.id);
    for (const [id, item] of Object.entries(this.state.server)) {
      if (gone(item.space)) delete this.state.server[Number(id)];
    }
    this.state.queue = this.state.queue.filter((c) => !('create' in c) || !gone(c.create.space));
    const joined = [...now].some((id) => !before.has(id));
    if (joined) this.state.since = 0;
    this.state.households = [...now];
    return joined;
  }

  /** The rows of `space` that match `query`, by name. */
  rows(space: Space, query: string, showWaiting: boolean): { rows: Row[]; total: number } {
    const home = this.entries().filter((e) => sameSpace(e.space, space));
    const found = home.filter((e) => matches(e.fields, query));
    found.sort((a, b) => {
      const byName = a.fields.name.toLowerCase().localeCompare(b.fields.name.toLowerCase());
      return byName !== 0 ? byName : a.order - b.order;
    });
    return {
      total: home.length,
      rows: found.map((e) => ({
        id: rowId(e.target),
        name: e.fields.name,
        place: e.fields.place ?? null,
        quantity: e.fields.quantity,
        note: e.fields.note ?? null,
        waiting: showWaiting && e.waiting,
      })),
    };
  }

  /** The server's items with the queue applied. */
  private entries(): Entry[] {
    const items: Entry[] = Object.values(this.state.server)
      .filter((item) => !item.deleted)
      .map((item) => ({
        target: { server: item.id },
        space: item.space,
        fields: { name: item.name, place: item.place, quantity: item.quantity, note: item.note },
        waiting: false,
        order: item.id,
      }));
    let local = Number.MAX_SAFE_INTEGER / 2;
    let rest = items;
    for (const change of this.state.queue) {
      if ('create' in change) {
        local += 1;
        const { key, space, ...fields } = change.create;
        rest.push({ target: { local: key }, space, fields, waiting: true, order: local });
      } else if ('update' in change) {
        const target = this.resolve(change.update.target);
        const entry = rest.find((e) => sameTarget(e.target, target));
        if (entry) {
          entry.fields = change.update.fields;
          entry.waiting = true;
        }
      } else {
        const target = this.resolve(change.delete.target);
        rest = rest.filter((e) => !sameTarget(e.target, target));
      }
    }
    return rest;
  }
}

interface Entry {
  target: Target;
  space: Space;
  fields: ItemFields;
  waiting: boolean;
  order: number;
}

const sameTarget = (a: Target, b: Target): boolean =>
  'server' in a ? 'server' in b && a.server === b.server : 'local' in b && a.local === b.local;

export const rowId = (target: Target): string =>
  'server' in target ? `s${target.server}` : `l${target.local}`;

function parseTarget(id: string): Target | null {
  if (id.startsWith('s')) {
    const n = Number(id.slice(1));
    return Number.isSafeInteger(n) ? { server: n } : null;
  }
  return id.startsWith('l') && id.length > 1 ? { local: id.slice(1) } : null;
}
