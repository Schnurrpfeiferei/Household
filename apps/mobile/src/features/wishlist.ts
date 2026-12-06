// Wishlists: gift ideas kept per person, or without a person.
// Port of apps/server/src/protocol/wishlist.rs.

import {
  Collection,
  rowId,
  sameSpace,
  type Creation,
  type Definition,
  type Entity,
  type Pending,
  type Space,
  type Target,
} from '../offline/collection';
import { chars, hasControl, isLine, tidyText } from './text';

export const MAX_FIELD_CHARS = 200;
export const MAX_LINK_CHARS = 2000;
export const MAX_NOTE_CHARS = 2000;

export type Refusal = 'title' | 'too-long' | 'link' | 'person';

/** Whether `link` is an http or https address with a host and no white space. */
export function isWebLink(link: string): boolean {
  const match = /^https?:\/\/([^/?#]*)/i.exec(link);
  return !!match && match[1] !== '' && !match[1].startsWith('@') && !/[\s\u0000-\u001f\u007f-\u009f]/.test(link);
}

// --- People ---

export interface Person extends Entity {
  name: string;
}
export interface CreatePerson extends Creation {
  name: string;
}
export type PersonOp = { rename: string } | { delete: true };

const personDefinition: Definition<Person, CreatePerson, PersonOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (person, op) => ('rename' in op ? { ...person, name: op.rename } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/people', body: create }),
  opRequest: (op, id) =>
    'rename' in op
      ? { method: 'PUT', path: `/api/people/${id}`, body: { name: op.rename } }
      : { method: 'DELETE', path: `/api/people/${id}` },
};

export class People extends Collection<Person, CreatePerson, PersonOp> {
  constructor() {
    super(personDefinition);
  }

  add(space: Space, name: string, key: string): Refusal | null {
    const tidy = name.trim();
    if (!isLine(tidy, MAX_FIELD_CHARS) || !tidy) return 'title';
    this.create({ key, space, name: tidy });
    return null;
  }

  rename(target: Target, name: string): Refusal | null {
    const tidy = name.trim();
    if (!isLine(tidy, MAX_FIELD_CHARS) || !tidy) return 'title';
    this.change(target, { rename: tidy });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }
}

// --- Wishes ---

export interface WishFields {
  title: string;
  note?: string | null;
  link?: string | null;
  got: boolean;
  /** The server's id of the person, when it has one. */
  person?: number | null;
  /** The creation key of a person made on this device that the server has not seen yet. */
  personKey?: string | null;
}

export interface Wish extends Entity, WishFields {}
export interface CreateWish extends Creation, WishFields {}
export type WishOp = { edit: WishFields } | { delete: true };

/** Trims every field and checks the result: the tidy fields, or what is wrong. */
export function tidy(fields: WishFields): { fields: WishFields } | { refusal: Refusal } {
  const title = fields.title.trim();
  const note = tidyText(fields.note);
  const link = tidyText(fields.link);
  if (!title || !isLine(title, MAX_FIELD_CHARS)) return { refusal: 'title' };
  if (note !== null && chars(note) > MAX_NOTE_CHARS) return { refusal: 'too-long' };
  if (link !== null && (chars(link) > MAX_LINK_CHARS || hasControl(link) || !isWebLink(link))) {
    return { refusal: 'link' };
  }
  return {
    fields: { title, note, link, got: fields.got, person: fields.person ?? null, personKey: fields.personKey ?? null },
  };
}

/** Whether every word of `query` is in the title, note or link, ignoring case. */
export function matches(fields: WishFields, query: string): boolean {
  const haystack = [fields.title, fields.note, fields.link]
    .filter((part): part is string => !!part)
    .join('\n')
    .toLowerCase();
  return query
    .split(/\s+/)
    .filter(Boolean)
    .every((word) => haystack.includes(word.toLowerCase()));
}

export interface WishRow {
  id: string;
  title: string;
  note: string | null;
  link: string | null;
  got: boolean;
  waiting: boolean;
}

export interface WishSection {
  /** The row id of the person, or null for wishes without one. */
  person: string | null;
  name: string | null;
  wishes: WishRow[];
}

/** The body the server reads: the person is the server's id, never a local key. */
function wire({ personKey, person, ...rest }: WishFields, people: People) {
  const id = personKey ? people.aliasOf(personKey) : undefined;
  return { ...rest, ...(id !== undefined ? { person: id } : person != null ? { person } : {}) };
}

const wishDefinition = (people: People): Definition<Wish, CreateWish, WishOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (wish, op) => ('edit' in op ? { ...wish, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/wishes', body: wire(create, people) }),
  opRequest: (op, id) =>
    'edit' in op
      ? { method: 'PUT', path: `/api/wishes/${id}`, body: wire(op.edit, people) }
      : { method: 'DELETE', path: `/api/wishes/${id}` },
});

export class Wishes extends Collection<Wish, CreateWish, WishOp> {
  constructor(private readonly people: People) {
    super(wishDefinition(people));
  }

  /**
   * A wish for a person made here waits until the server has that person. If
   * that creation was refused, the wish can never be made and is dropped.
   */
  override next(): Pending<CreateWish, WishOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const fields = 'create' in pending ? pending.create : 'edit' in pending.op ? pending.op.edit : null;
      const key = fields?.personKey;
      if (!key || this.people.aliasOf(key) !== undefined) return pending;
      if (this.people.hasCreate(key)) return null;
      this.refused();
    }
  }

  /** The row id of the person a wish is for, as `People` rows spell it. */
  private personOf(wish: WishFields): string | null {
    if (wish.personKey) {
      const id = this.people.aliasOf(wish.personKey);
      return id !== undefined ? `s${id}` : `l${wish.personKey}`;
    }
    return wish.person != null ? `s${wish.person}` : null;
  }

  private personId(row: string | null, space: Space): Pick<WishFields, 'person' | 'personKey'> | Refusal {
    if (row === null) return { person: null, personKey: null };
    const target = this.people.target(row);
    const entry = target && this.people.entries().find((e) => rowId(e.target) === row);
    if (!entry || !sameSpace(entry.data.space, space)) return 'person';
    return 'server' in entry.target
      ? { person: entry.target.server, personKey: null }
      : { person: null, personKey: entry.target.local };
  }

  /** `person` is a row id of `People`, or null. A person must be of the same space. */
  add(space: Space, fields: Omit<WishFields, 'person' | 'personKey'>, person: string | null, key: string): Refusal | null {
    const who = this.personId(person, space);
    if (typeof who === 'string') return who;
    const result = tidy({ ...fields, ...who });
    if ('refusal' in result) return result.refusal;
    this.create({ key, space, ...result.fields });
    return null;
  }

  edit(target: Target, space: Space, fields: Omit<WishFields, 'person' | 'personKey'>, person: string | null): Refusal | null {
    const who = this.personId(person, space);
    if (typeof who === 'string') return who;
    const result = tidy({ ...fields, ...who });
    if ('refusal' in result) return result.refusal;
    this.change(target, { edit: result.fields });
    return null;
  }

  /** Sets the "got" box and nothing else. */
  setGot(target: Target, got: boolean): void {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (entry) this.change(target, { edit: { ...entry.data, got } });
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** How many wishes are for the person; deleting the person deletes them. */
  countFor(person: string): number {
    return this.entries().filter((e) => this.personOf(e.data) === person).length;
  }

  /**
   * The wishes of `space` that match `search`: those without a person first,
   * then a section per person by name. Open wishes come before got ones.
   */
  sections(space: Space, search: string, showWaiting: boolean): WishSection[] {
    const people = this.people
      .entries()
      .filter((e) => sameSpace(e.data.space, space))
      .map((e) => ({ id: rowId(e.target), name: e.data.name, order: e.order }))
      .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || a.order - b.order);
    const known = new Set(people.map((p) => p.id));
    const mine = this.entries()
      .filter((e) => sameSpace(e.data.space, space) && matches(e.data, search))
      // A wish whose person is gone is gone too.
      .filter((e) => {
        const person = this.personOf(e.data);
        return person === null || known.has(person);
      })
      .sort(
        (a, b) =>
          Number(a.data.got) - Number(b.data.got) ||
          a.data.title.toLowerCase().localeCompare(b.data.title.toLowerCase()) ||
          a.order - b.order,
      );
    const rowOf = (e: (typeof mine)[number]): WishRow => ({
      id: rowId(e.target),
      title: e.data.title,
      note: e.data.note ?? null,
      link: e.data.link ?? null,
      got: e.data.got,
      waiting: showWaiting && e.waiting,
    });
    const searching = search.trim() !== '';
    const sections: WishSection[] = [];
    const loose = mine.filter((e) => this.personOf(e.data) === null).map(rowOf);
    if (loose.length) sections.push({ person: null, name: null, wishes: loose });
    for (const p of people) {
      const wishes = mine.filter((e) => this.personOf(e.data) === p.id).map(rowOf);
      if (wishes.length || !searching) sections.push({ person: p.id, name: p.name, wishes });
    }
    return sections;
  }
}
