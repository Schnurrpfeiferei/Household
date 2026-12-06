// The pantry: staples that recipes leave off shopping lists. It lives on the
// server, so reading and changing it needs a connection.
// Port of apps/server/src/protocol/pantry.rs.

import type { Space } from '../offline/collection';
import { isLine } from './text';

export interface Staple {
  id: number;
  name: string;
}

export const MAX_STAPLE_CHARS = 100;

/** Trims and collapses white space; null when the name is empty or not a plain line. */
export function tidyStaple(name: string): string | null {
  const tidy = name.trim().split(/\s+/u).join(' ');
  return tidy && isLine(tidy, MAX_STAPLE_CHARS) ? tidy : null;
}

/** What names are compared by: case and extra white space are ignored, nothing else. */
export const stapleKey = (name: string): string => name.trim().split(/\s+/u).join(' ').toLowerCase();

/** Whether the pantry has a staple with exactly this name, "salt" is "Salt " but not "sea salt". */
export const isStaple = (staples: Staple[], name: string): boolean => staples.some((s) => stapleKey(s.name) === stapleKey(name));

export type Send = <T>(method: string, path: string, body?: unknown) => Promise<T>;

const spaceBody = (space: Space) => (space.kind === 'household' ? { kind: 'household', id: space.id } : { kind: 'personal' });

/** The staples of a space; the first call makes the pantry with the defaults in `language`. */
export async function loadPantry(send: Send, space: Space, language: string): Promise<Staple[]> {
  const query = new URLSearchParams({ language });
  if (space.kind === 'household') query.set('household', String(space.id));
  return (await send<{ staples: Staple[] }>('GET', `/api/pantry?${query}`)).staples;
}

export const addStaple = (send: Send, space: Space, name: string, language: string): Promise<Staple> =>
  send<Staple>('POST', '/api/pantry', { space: spaceBody(space), name, language });

export const removeStaple = (send: Send, id: number): Promise<void> => send<void>('DELETE', `/api/pantry/${id}`);

export async function resetPantry(send: Send, space: Space, language: string): Promise<Staple[]> {
  return (await send<{ staples: Staple[] }>('POST', '/api/pantry/reset', { space: spaceBody(space), language })).staples;
}

/** The staples by name, as they are listed. */
export const sorted = (staples: Staple[]): Staple[] => [...staples].sort((a, b) => stapleKey(a.name).localeCompare(stapleKey(b.name)));
