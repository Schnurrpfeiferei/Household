// Contacts: people and services a household uses.
// Port of apps/server/src/protocol/contact.rs and crates/core/src/contacts.rs.

import {
  Collection,
  rowId,
  sameSpace,
  type Creation,
  type Definition,
  type Entity,
  type Space,
  type Target,
} from '../offline/collection';
import { chars, isLine, tidyText } from './text';

export const MAX_FIELD_CHARS = 200;
export const MAX_NOTE_CHARS = 2000;
export const MAX_EMAIL_CHARS = 254;

export interface ContactFields {
  name: string;
  role?: string | null;
  phone?: string | null;
  email?: string | null;
  note?: string | null;
}

export interface Contact extends Entity, ContactFields {}

export interface CreateContact extends Creation, ContactFields {}

export type ContactOp = { update: ContactFields } | { delete: true };

export type Problem = 'name' | 'too-long' | 'phone' | 'email';

/** Digits with the usual separators, and a plus sign only at the start. */
export function isPhone(text: string): boolean {
  return (
    /\d/.test(text) && [...text].every((c, i) => /\d/.test(c) || ' -./()'.includes(c) || (i === 0 && c === '+'))
  );
}

export function isEmail(text: string): boolean {
  if (chars(text) > MAX_EMAIL_CHARS || /[\s\u0000-\u001f\u007f-\u009f]/.test(text)) return false;
  const at = text.indexOf('@');
  if (at < 1) return false;
  const domain = text.slice(at + 1);
  return !domain.includes('@') && domain.includes('.') && !domain.startsWith('.') && !domain.endsWith('.');
}

/** `tel:` link of a phone number, with only digits and a leading plus. */
export const callLink = (phone: string): string => `tel:${phone.replace(/[^\d+]/g, '')}`;

/** `mailto:` link of an address, with the characters that would end it escaped. */
export const emailLink = (email: string): string =>
  `mailto:${email.replace(/[%?#&]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase().padStart(2, '0')}`)}`;

export function tidy(fields: ContactFields): { fields: ContactFields } | { problem: Problem } {
  const name = fields.name.trim();
  const role = tidyText(fields.role);
  const phone = tidyText(fields.phone);
  const email = tidyText(fields.email);
  const note = tidyText(fields.note);
  if (!name || !isLine(name, MAX_FIELD_CHARS)) return { problem: 'name' };
  if (role !== null && !isLine(role, MAX_FIELD_CHARS)) return { problem: 'too-long' };
  if (note !== null && chars(note) > MAX_NOTE_CHARS) return { problem: 'too-long' };
  if (phone !== null) {
    if (!isLine(phone, MAX_FIELD_CHARS)) return { problem: 'too-long' };
    if (!isPhone(phone)) return { problem: 'phone' };
  }
  if (email !== null && !isEmail(email)) return { problem: 'email' };
  return { fields: { name, role, phone, email, note } };
}

/** Whether `query` is in any field. A phone number is also found by its digits. */
export function matches(fields: ContactFields, query: string): boolean {
  if (!query) return true;
  const needle = query.toLowerCase();
  const digits = query.replace(/\D/g, '');
  const has = (value?: string | null) => !!value && value.toLowerCase().includes(needle);
  return (
    fields.name.toLowerCase().includes(needle) ||
    has(fields.role) ||
    has(fields.phone) ||
    has(fields.email) ||
    has(fields.note) ||
    (digits !== '' && !!fields.phone && fields.phone.replace(/\D/g, '').includes(digits))
  );
}

const definition: Definition<Contact, CreateContact, ContactOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (contact, op) => ('update' in op ? { ...contact, ...op.update } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/contacts', body: create }),
  opRequest: (op, id) =>
    'update' in op
      ? { method: 'PUT', path: `/api/contacts/${id}`, body: op.update }
      : { method: 'DELETE', path: `/api/contacts/${id}` },
};

export interface ContactRow {
  id: string;
  contact: ContactFields;
  waiting: boolean;
}

export class Contacts extends Collection<Contact, CreateContact, ContactOp> {
  constructor() {
    super(definition);
  }

  add(space: Space, fields: ContactFields, key: string): Problem | null {
    const result = tidy(fields);
    if ('problem' in result) return result.problem;
    this.create({ key, space, ...result.fields });
    return null;
  }

  edit(target: Target, fields: ContactFields): Problem | null {
    const result = tidy(fields);
    if ('problem' in result) return result.problem;
    this.change(target, { update: result.fields });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  rows(space: Space, query: string, showWaiting: boolean): { rows: ContactRow[]; total: number } {
    const home = this.entries().filter((e) => sameSpace(e.data.space, space));
    const found = home.filter((e) => matches(e.data, query.trim()));
    found.sort(
      (a, b) => a.data.name.toLowerCase().localeCompare(b.data.name.toLowerCase()) || a.order - b.order,
    );
    return {
      total: home.length,
      rows: found.map((e) => ({
        id: rowId(e.target),
        contact: e.data,
        waiting: showWaiting && e.waiting,
      })),
    };
  }
}
