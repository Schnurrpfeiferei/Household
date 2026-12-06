// Notes. Port of apps/server/src/protocol/note.rs and crates/core/src/notes.rs.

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
import { chars, hasControl, tidyText } from './text';

export const MAX_TITLE_CHARS = 200;
export const MAX_TEXT_CHARS = 20000;
export const SNIPPET_CHARS = 120;

export interface NoteFields {
  title?: string | null;
  text?: string | null;
}

export interface Note extends Entity, NoteFields {
  /** When it was made, in milliseconds since the Unix epoch. */
  created: number;
}

export interface CreateNote extends Creation, NoteFields {
  created: number;
}

export type NoteOp = { edit: NoteFields } | { delete: true };

export type Refusal = 'empty' | 'title' | 'text';

/** Trims both parts, treats white space as nothing, and needs at least one left. */
export function tidy(fields: NoteFields): { fields: NoteFields } | { refusal: Refusal } {
  const title = tidyText(fields.title);
  const text = tidyText(fields.text);
  if (title === null && text === null) return { refusal: 'empty' };
  if (title !== null && (chars(title) > MAX_TITLE_CHARS || hasControl(title))) return { refusal: 'title' };
  if (text !== null && chars(text) > MAX_TEXT_CHARS) return { refusal: 'text' };
  return { fields: { title, text } };
}

const definition: Definition<Note, CreateNote, NoteOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (note, op) => ('edit' in op ? { ...note, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/notes', body: create }),
  opRequest: (op, id) =>
    'edit' in op
      ? { method: 'PUT', path: `/api/notes/${id}`, body: op.edit }
      : { method: 'DELETE', path: `/api/notes/${id}` },
};

export interface NoteRow {
  id: string;
  title: string | null;
  text: string | null;
  /** The title, or the first line of the text when there is none. */
  heading: string;
  snippet: string | null;
  created: number;
  waiting: boolean;
}

export class Notes extends Collection<Note, CreateNote, NoteOp> {
  constructor() {
    super(definition);
  }

  add(space: Space, fields: NoteFields, key: string, now: number): Refusal | null {
    const result = tidy(fields);
    if ('refusal' in result) return result.refusal;
    this.create({ key, space, created: now, ...result.fields });
    return null;
  }

  edit(target: Target, fields: NoteFields): Refusal | null {
    const result = tidy(fields);
    if ('refusal' in result) return result.refusal;
    this.change(target, { edit: result.fields });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The notes of `space` whose title or text contains `search`, newest first. */
  rows(space: Space, search: string, showWaiting: boolean): NoteRow[] {
    const needle = search.trim().toLowerCase();
    return this.entries()
      .filter((e) => sameSpace(e.data.space, space))
      .filter(
        (e) =>
          needle === '' ||
          [e.data.title, e.data.text].some((part) => !!part && part.toLowerCase().includes(needle)),
      )
      .sort((a, b) => b.data.created - a.data.created || b.order - a.order)
      .map((e) => row(e.data, rowId(e.target), showWaiting && e.waiting));
  }
}

function row(note: Note, id: string, waiting: boolean): NoteRow {
  const text = note.text ?? '';
  let heading: string;
  let rest: string;
  if (note.title) {
    heading = note.title;
    rest = text;
  } else {
    // A missing title is stood in for by the first line of the text.
    const [first, ...others] = text.split('\n');
    heading = first.trim();
    rest = others.join('\n').trim();
  }
  const snippet = [...rest].slice(0, SNIPPET_CHARS).join('');
  return {
    id,
    title: note.title ?? null,
    text: note.text ?? null,
    heading,
    snippet: snippet || null,
    created: note.created,
    waiting,
  };
}
