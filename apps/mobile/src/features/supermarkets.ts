// Supermarket routes: the order in which sections are met when walking a shop.
//
// SOURCE OF THE DATA: the standard route is the usual order of a European
// supermarket (fresh food first, household last). The chains' routes are
// ESTIMATES made for this app from how such shops are commonly laid out: they
// are not published by the chains, differ from shop to shop, and each says so
// (`source: 'estimate'`). Nothing here is measured. Chain names are plain data.

import { SECTIONS, type Section } from './aisles';

export interface Supermarket {
  /** A short identifier of lower case letters, digits and dashes; the server keeps it on moved items. */
  id: string;
  name: string;
  route: Section[];
  source: 'standard' | 'estimate';
}

/** A route with every section exactly once, "other" last. */
function route(first: Exclude<Section, 'other'>[]): Section[] {
  const rest = SECTIONS.filter((s) => s !== 'other' && !first.includes(s));
  return [...first, ...rest, 'other'];
}

export const STANDARD: Supermarket = {
  id: 'standard',
  name: 'Standard',
  route: route(['produce', 'bakery', 'meat', 'fish', 'dairy', 'frozen', 'dry', 'canned', 'spices', 'drinks', 'snacks', 'household']),
  source: 'standard',
};

export const CHAINS: Supermarket[] = [
  { id: 'aldi', name: 'Aldi', source: 'estimate', route: route(['produce', 'bakery', 'dry', 'canned', 'spices', 'snacks', 'drinks', 'dairy', 'meat', 'fish', 'frozen', 'household']) },
  { id: 'lidl', name: 'Lidl', source: 'estimate', route: route(['produce', 'bakery', 'dry', 'canned', 'spices', 'dairy', 'meat', 'fish', 'frozen', 'snacks', 'drinks', 'household']) },
  { id: 'rewe', name: 'Rewe', source: 'estimate', route: route(['produce', 'bakery', 'dairy', 'meat', 'fish', 'dry', 'canned', 'spices', 'snacks', 'drinks', 'frozen', 'household']) },
  { id: 'edeka', name: 'Edeka', source: 'estimate', route: route(['produce', 'bakery', 'meat', 'fish', 'dairy', 'dry', 'canned', 'spices', 'frozen', 'snacks', 'drinks', 'household']) },
  { id: 'carrefour', name: 'Carrefour', source: 'estimate', route: route(['produce', 'bakery', 'fish', 'meat', 'dairy', 'dry', 'canned', 'spices', 'drinks', 'snacks', 'frozen', 'household']) },
  { id: 'mercadona', name: 'Mercadona', source: 'estimate', route: route(['produce', 'meat', 'fish', 'dairy', 'bakery', 'dry', 'canned', 'spices', 'drinks', 'snacks', 'frozen', 'household']) },
  { id: 'tesco', name: 'Tesco', source: 'estimate', route: route(['produce', 'bakery', 'meat', 'fish', 'dairy', 'dry', 'canned', 'spices', 'snacks', 'drinks', 'frozen', 'household']) },
  { id: 'coop', name: 'Coop', source: 'estimate', route: route(['produce', 'bakery', 'dairy', 'meat', 'fish', 'dry', 'canned', 'spices', 'frozen', 'drinks', 'snacks', 'household']) },
];

export const ALL: Supermarket[] = [STANDARD, ...CHAINS];

export const find = (id: string | null | undefined): Supermarket | null => ALL.find((s) => s.id === id) ?? null;

/** The chains whose name contains the words typed, ignoring case; the standard route is always offered. */
export function search(query: string): Supermarket[] {
  const words = query.toLowerCase().split(/\s+/u).filter(Boolean);
  return ALL.filter((s) => s.id === 'standard' || words.every((w) => s.name.toLowerCase().includes(w)));
}

export interface Group<T> {
  section: Section;
  rows: T[];
}

/**
 * Rows grouped by section in the order of `shop`. A section without rows has no
 * group; a row of an unknown section is in "other", which is last, so no row is
 * hidden.
 */
export function group<T>(rows: T[], sectionOf: (row: T) => Section, shop: Supermarket): Group<T>[] {
  const known = new Set<Section>(shop.route);
  const order = (s: Section) => (known.has(s) ? shop.route.indexOf(s) : shop.route.length);
  const by = new Map<Section, T[]>();
  for (const row of rows) {
    const s = known.has(sectionOf(row)) ? sectionOf(row) : 'other';
    by.set(s, [...(by.get(s) ?? []), row]);
  }
  return [...by.entries()].sort((a, b) => order(a[0]) - order(b[0])).map(([section, rows]) => ({ section, rows }));
}

// --- The choice, kept on the device ---

export interface Storage {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

const KEY = 'household.supermarket';

export async function loadChoice(storage: Storage): Promise<Supermarket> {
  try {
    return find(await storage.getItem(KEY)) ?? STANDARD;
  } catch {
    return STANDARD;
  }
}

export async function saveChoice(storage: Storage, shop: Supermarket): Promise<void> {
  try {
    await storage.setItem(KEY, shop.id);
  } catch {
    // The choice is only a convenience.
  }
}
