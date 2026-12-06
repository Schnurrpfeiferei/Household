// What every list that works without a connection has in common: what this
// device knows from the server, a queue of changes the server has not seen yet,
// and the rules that turn both into the entries a screen draws. No I/O happens
// here. Port of the shared shape of crates/core/src/{inventory,tasks,contacts,
// notes,calendar}.rs.
//
// A thing deleted on the server stays there as an empty record, so that a
// device that was offline learns of it; here it is kept and never shown.

export type Space = { kind: 'personal' } | { kind: 'household'; id: number };

export const personal: Space = { kind: 'personal' };

export const sameSpace = (a: Space, b: Space): boolean =>
  a.kind === 'personal' ? b.kind === 'personal' : b.kind === 'household' && a.id === b.id;

/** What the server sends for every kind of thing. */
export interface Entity {
  id: number;
  space: Space;
  deleted?: boolean;
  /** Position of the latest change in the server's order. Higher wins. */
  version: number;
}

/** What a device sends to make a thing. The key only makes a retry safe. */
export interface Creation {
  key: string;
  space: Space;
}

/** Which thing a change is about. */
export type Target = { server: number } | { local: string };

export interface HttpRequest {
  method: 'POST' | 'PUT' | 'DELETE';
  path: string;
  body?: unknown;
}

/** What differs between the kinds of thing. */
export interface Definition<E extends Entity, C extends Creation, O> {
  /** The thing as it looks before the server has seen it. */
  fromCreate(create: C): E;
  /** The thing with a change applied, or null when the change removes it. */
  apply(entity: E, op: O): E | null;
  createRequest(create: C): HttpRequest;
  opRequest(op: O, id: number): HttpRequest;
}

export type Change<C, O> = { create: C } | { target: Target; op: O };

/** What to send next. */
export type Pending<C, O> = { create: C } | { item: number; op: O };

export interface Entry<E> {
  target: Target;
  /** The thing with the queue applied. */
  data: E;
  /** A change to it has not reached the server yet. */
  waiting: boolean;
  /** Oldest first: server ids, then things made here in the order made. */
  order: number;
}

export interface Snapshot<E, C, O> {
  user: number | null;
  server: Record<number, E>;
  queue: Change<C, O>[];
  since: number;
  households: number[];
  aliases: Record<string, number>;
}

export interface ListResponse<E> {
  items: E[];
  head: number;
}

const empty = <E, C, O>(user: number | null): Snapshot<E, C, O> => ({
  user,
  server: {},
  queue: [],
  since: 0,
  households: [],
  aliases: {},
});

export const sameTarget = (a: Target, b: Target): boolean =>
  'server' in a ? 'server' in b && a.server === b.server : 'local' in b && a.local === b.local;

export const rowId = (target: Target): string =>
  'server' in target ? `s${target.server}` : `l${target.local}`;

export function parseRowId(id: string): Target | null {
  if (id.startsWith('s')) {
    const n = Number(id.slice(1));
    return Number.isSafeInteger(n) ? { server: n } : null;
  }
  return id.startsWith('l') && id.length > 1 ? { local: id.slice(1) } : null;
}

export class Collection<E extends Entity, C extends Creation, O> {
  private state: Snapshot<E, C, O> = empty(null);

  constructor(private readonly def: Definition<E, C, O>) {}

  /** What to save on the device. */
  snapshot(): Snapshot<E, C, O> {
    return this.state;
  }

  restore(saved: Snapshot<E, C, O>): void {
    this.state = { ...empty(null), ...saved };
  }

  get since(): number {
    return this.state.since;
  }

  /** How many changes wait to be sent. */
  get queued(): number {
    return this.state.queue.length;
  }

  /** Starts afresh unless these are `user`'s things. */
  belongTo(user: number): void {
    if (this.state.user !== user) this.state = empty(user);
  }

  create(create: C): void {
    this.state.queue.push({ create });
  }

  change(target: Target, op: O): void {
    this.state.queue.push({ target: this.resolve(target), op });
  }

  /** The id the server gave to the thing made here with `key`, once it did. */
  aliasOf(key: string): number | undefined {
    return this.state.aliases[key];
  }

  /** Whether the creation with `key` still waits to be sent. */
  hasCreate(key: string): boolean {
    return this.state.queue.some((c) => 'create' in c && c.create.key === key);
  }

  /** The thing a row stands for, if it is still there. */
  target(id: string): Target | null {
    const parsed = parseRowId(id);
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
   * The change to send next, or null with an empty queue. A change to a thing
   * that was never created, because the server refused it, is dropped.
   */
  next(): Pending<C, O> | null {
    for (;;) {
      const change = this.state.queue[0];
      if (!change) return null;
      if ('create' in change) return { create: change.create };
      const target = this.resolve(change.target);
      if ('local' in target) {
        this.state.queue.shift();
        continue;
      }
      return { item: target.server, op: change.op };
    }
  }

  request(pending: Pending<C, O>): HttpRequest {
    return 'create' in pending
      ? this.def.createRequest(pending.create)
      : this.def.opRequest(pending.op, pending.item);
  }

  /** The server took the first change in the queue and answered with the thing. */
  sent(entity: E): void {
    const first = this.state.queue[0];
    if (first && 'create' in first) this.state.aliases[first.create.key] = entity.id;
    this.state.queue.shift();
    this.merge(entity);
  }

  /** The server refused the first change for good. */
  refused(): void {
    this.state.queue.shift();
  }

  /** Takes a thing from the server if it is newer than ours. */
  merge(entity: E): void {
    const known = this.state.server[entity.id];
    if (!known || known.version < entity.version) this.state.server[entity.id] = entity;
  }

  fetched(response: ListResponse<E>): void {
    response.items.forEach((entity) => this.merge(entity));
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
    for (const [id, entity] of Object.entries(this.state.server)) {
      if (gone(entity.space)) delete this.state.server[Number(id)];
    }
    this.state.queue = this.state.queue.filter((c) => !('create' in c) || !gone(c.create.space));
    const joined = [...now].some((id) => !before.has(id));
    if (joined) this.state.since = 0;
    this.state.households = [...now];
    return joined;
  }

  /** The server's things with the queue applied. Deleted things are left out. */
  entries(): Entry<E>[] {
    let entries: Entry<E>[] = Object.values(this.state.server)
      .filter((e) => !e.deleted)
      .map((data) => ({ target: { server: data.id }, data, waiting: false, order: data.id }));
    let local = Number.MAX_SAFE_INTEGER / 2;
    for (const change of this.state.queue) {
      if ('create' in change) {
        local += 1;
        entries.push({
          target: { local: change.create.key },
          data: this.def.fromCreate(change.create),
          waiting: true,
          order: local,
        });
        continue;
      }
      const target = this.resolve(change.target);
      const next: Entry<E>[] = [];
      for (const entry of entries) {
        if (!sameTarget(entry.target, target)) {
          next.push(entry);
          continue;
        }
        const data = this.def.apply(entry.data, change.op);
        if (data) next.push({ ...entry, data, waiting: true });
      }
      entries = next;
    }
    return entries;
  }
}
