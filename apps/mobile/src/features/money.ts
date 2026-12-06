// Expenses by category. Amounts are whole cents, so sums are exact.
// Port of apps/server/src/protocol/money.rs.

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
import { isDay, isLine } from './text';

export const MAX_CATEGORY_NAME_CHARS = 100;
export const MAX_NOTE_CHARS = 500;
export const MAX_AMOUNT_CENTS = 100_000_000_000;
export const CURRENCIES = ['EUR', 'USD', 'GBP', 'CHF', 'SEK', 'NOK', 'DKK', 'PLN', 'CZK', 'CAD', 'AUD', 'NZD'] as const;
export const DEFAULT_CURRENCY = 'EUR';

/** The categories a new space starts with; texts are `money-cat-<key>`. */
export const BUILT_IN_CATEGORIES = ['groceries', 'eating_out', 'home', 'transport', 'health', 'fun', 'clothing', 'gifts', 'snacks', 'other'] as const;

export type Refusal = 'name' | 'amount' | 'day' | 'note' | 'category';

/**
 * Reads what a person typed as whole cents: `12`, `12,50`, `12.5` and
 * `1.234,56`. Anything else is refused, including `1.234` (a thousand or a
 * decimal?), more than two decimals, signs, spaces inside and zero.
 */
export function parseMoney(text: string): number | null {
  const t = text.trim();
  let whole: string;
  let fraction = '';
  let match: RegExpMatchArray | null;
  if ((match = t.match(/^(\d{1,3}(?:\.\d{3})+),(\d{1,2})$/))) {
    whole = match[1].replaceAll('.', '');
    fraction = match[2];
  } else if ((match = t.match(/^(\d+)(?:[.,](\d{1,2}))?$/))) {
    whole = match[1];
    fraction = match[2] ?? '';
  } else return null;
  const cents = Number(whole) * 100 + Number(fraction.padEnd(2, '0') || '0');
  return Number.isSafeInteger(cents) && cents >= 1 && cents <= MAX_AMOUNT_CENTS ? cents : null;
}

/** Cents written for people in `currency` and `locale`; the sum is never rounded. */
export function formatMoney(cents: number, currency: string, locale: string): string {
  return new Intl.NumberFormat(locale, { style: 'currency', currency, currencyDisplay: 'narrowSymbol' }).format(cents / 100);
}

/** Cents for an input field: always a dot, two decimals, so it reads back the same. */
export const centsToInput = (cents: number): string => `${Math.trunc(cents / 100)}.${String(cents % 100).padStart(2, '0')}`;

/** A fixed identifier made from text, shaped like a UUID, so that two devices seeding the same category make one. */
export function stableKey(text: string): string {
  let h1 = 0xdeadbeef;
  let h2 = 0x41c6ce57;
  let h3 = 0x9e3779b9;
  let h4 = 0x85ebca6b;
  for (let i = 0; i < text.length; i += 1) {
    const c = text.charCodeAt(i);
    h1 = Math.imul(h1 ^ c, 2654435761);
    h2 = Math.imul(h2 ^ c, 1597334677);
    h3 = Math.imul(h3 ^ c, 2246822507);
    h4 = Math.imul(h4 ^ c, 3266489909);
  }
  h1 = Math.imul(h3 ^ (h1 >>> 18), 2246822507) ^ Math.imul(h4 ^ (h2 >>> 22), 3266489909);
  h2 = Math.imul(h4 ^ (h2 >>> 17), 2246822507) ^ Math.imul(h1 ^ (h3 >>> 19), 3266489909);
  h3 = Math.imul(h1 ^ (h3 >>> 18), 2246822507) ^ Math.imul(h2 ^ (h4 >>> 22), 3266489909);
  h4 = Math.imul(h2 ^ (h4 >>> 17), 2246822507) ^ Math.imul(h3 ^ (h1 >>> 19), 3266489909);
  const hex = [h1, h2, h3, h4].map((n) => (n >>> 0).toString(16).padStart(8, '0')).join('');
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-4${hex.slice(13, 16)}-a${hex.slice(17, 20)}-${hex.slice(20, 32)}`;
}

export const spaceKey = (space: Space): string => (space.kind === 'personal' ? 'personal' : `household-${space.id}`);

// --- Categories ---

export interface Category extends Entity {
  name: string;
}
export interface CreateCategory extends Creation {
  name: string;
}
export type CategoryOp = { rename: string } | { delete: true };

const categoryDefinition: Definition<Category, CreateCategory, CategoryOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (category, op) => ('rename' in op ? { ...category, name: op.rename } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/expense-categories', body: create }),
  opRequest: (op, id) =>
    'rename' in op
      ? { method: 'PUT', path: `/api/expense-categories/${id}`, body: { name: op.rename } }
      : { method: 'DELETE', path: `/api/expense-categories/${id}` },
};

export class ExpenseCategories extends Collection<Category, CreateCategory, CategoryOp> {
  constructor() {
    super(categoryDefinition);
  }

  add(space: Space, name: string, key: string): Refusal | null {
    const tidy = name.trim().replace(/\s+/g, ' ');
    if (!tidy || !isLine(tidy, MAX_CATEGORY_NAME_CHARS)) return 'name';
    this.create({ key, space, name: tidy });
    return null;
  }

  rename(target: Target, name: string): Refusal | null {
    const tidy = name.trim().replace(/\s+/g, ' ');
    if (!tidy || !isLine(tidy, MAX_CATEGORY_NAME_CHARS)) return 'name';
    this.change(target, { rename: tidy });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  inSpace(space: Space): { id: string; name: string }[] {
    return this.entries()
      .filter((e) => sameSpace(e.data.space, space))
      .sort((a, b) => a.data.name.toLowerCase().localeCompare(b.data.name.toLowerCase()) || a.order - b.order)
      .map((e) => ({ id: rowId(e.target), name: e.data.name }));
  }

  /**
   * Gives a space the built-in categories, once: with the names of
   * `names(key)`, under fixed keys so that devices seeding together make one
   * set. Does nothing when the space has categories or was seeded before
   * (people may delete them all).
   */
  seed(space: Space, names: (key: string) => string, seeded: Set<string>): boolean {
    const mark = spaceKey(space);
    if (seeded.has(mark) || this.inSpace(space).length > 0) return false;
    seeded.add(mark);
    for (const key of BUILT_IN_CATEGORIES) this.add(space, names(key), stableKey(`${mark}:${key}`));
    return true;
  }
}

// --- Expenses ---

export interface ExpenseFields {
  amount: number;
  day: string;
  note: string;
  /** The server's id of the category, or the creation key of one made on this device. */
  category?: number | null;
  categoryKey?: string | null;
}
export interface Expense extends Entity, ExpenseFields {}
export interface CreateExpense extends Creation, ExpenseFields {}
export type ExpenseOp = { edit: ExpenseFields } | { delete: true };

export interface ExpenseRow {
  id: string;
  amount: number;
  day: string;
  note: string;
  /** The row id of the category, or null for none (or one that is gone). */
  category: string | null;
  categoryName: string | null;
  waiting: boolean;
}

export interface Filter {
  /** A category row, `none` for expenses without one, or null for all. */
  category: string | 'none' | null;
  search: string;
}

const wire = ({ categoryKey, category, ...rest }: ExpenseFields, categories: ExpenseCategories) => {
  const c = categoryKey ? categories.aliasOf(categoryKey) : undefined;
  const id = c !== undefined ? c : category;
  return { ...rest, ...(id != null ? { category: id } : {}) };
};

const expenseDefinition = (categories: ExpenseCategories): Definition<Expense, CreateExpense, ExpenseOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (expense, op) => ('edit' in op ? { ...expense, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/expenses', body: { ...wire(create, categories), space: create.space, key: create.key } }),
  opRequest: (op, id) =>
    'edit' in op ? { method: 'PUT', path: `/api/expenses/${id}`, body: wire(op.edit, categories) } : { method: 'DELETE', path: `/api/expenses/${id}` },
});

/** `YYYY-MM` of a day. */
export const monthOf = (day: string): string => day.slice(0, 7);

/** The month before or after `month`. */
export function shiftMonth(month: string, by: number): string {
  const [y, m] = month.split('-').map(Number);
  const index = y * 12 + (m - 1) + by;
  return `${Math.floor(index / 12)}-${String((index % 12) + 1).padStart(2, '0')}`;
}

export class Expenses extends Collection<Expense, CreateExpense, ExpenseOp> {
  constructor(private readonly categories: ExpenseCategories) {
    super(expenseDefinition(categories));
  }

  /** An expense waits until the server has its category; if that was refused, the expense is dropped. */
  override next(): Pending<CreateExpense, ExpenseOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const f = 'create' in pending ? pending.create : 'edit' in pending.op ? pending.op.edit : null;
      const key = f?.categoryKey;
      if (!key || this.categories.aliasOf(key) !== undefined) return pending;
      if (this.categories.hasCreate(key)) return null;
      this.refused();
    }
  }

  private categoryOf(e: ExpenseFields): string | null {
    if (e.categoryKey) {
      const alias = this.categories.aliasOf(e.categoryKey);
      return alias !== undefined ? `s${alias}` : `l${e.categoryKey}`;
    }
    return e.category != null ? `s${e.category}` : null;
  }

  private check(amountText: string, day: string, note: string): { amount: number } | Refusal {
    const amount = parseMoney(amountText);
    if (amount === null) return 'amount';
    if (!isDay(day)) return 'day';
    if ([...note.trim()].length > MAX_NOTE_CHARS || /[\u0000-\u0009\u000b-\u001f\u007f-\u009f]/.test(note)) return 'note';
    return { amount };
  }

  private categoryParts(space: Space, row: string | null): Pick<ExpenseFields, 'category' | 'categoryKey'> | Refusal {
    if (row === null) return { category: null, categoryKey: null };
    const found = this.categories.entries().find((e) => rowId(e.target) === row);
    if (!found || !sameSpace(found.data.space, space)) return 'category';
    return 'server' in found.target ? { category: found.target.server, categoryKey: null } : { category: null, categoryKey: found.target.local };
  }

  add(space: Space, input: { amount: string; day: string; note: string; categoryRow: string | null }, key: string): Refusal | null {
    const checked = this.check(input.amount, input.day, input.note);
    if (typeof checked === 'string') return checked;
    const parts = this.categoryParts(space, input.categoryRow);
    if (typeof parts === 'string') return parts;
    this.create({ key, space, amount: checked.amount, day: input.day, note: input.note.trim(), ...parts });
    return null;
  }

  edit(target: Target, input: { amount: string; day: string; note: string; categoryRow: string | null }): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'category';
    const checked = this.check(input.amount, input.day, input.note);
    if (typeof checked === 'string') return checked;
    const parts = this.categoryParts(entry.data.space, input.categoryRow);
    if (typeof parts === 'string') return parts;
    this.change(target, { edit: { amount: checked.amount, day: input.day, note: input.note.trim(), ...parts } });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The expenses of a month in a space, newest first. A category that is gone leaves the expense without one. */
  rows(space: Space, month: string, filter: Filter, showWaiting: boolean): ExpenseRow[] {
    const names = new Map(this.categories.inSpace(space).map((c) => [c.id, c.name]));
    const words = filter.search.toLowerCase().split(/\s+/).filter(Boolean);
    const rows: ExpenseRow[] = [];
    for (const e of this.entries()) {
      if (!sameSpace(e.data.space, space) || monthOf(e.data.day) !== month) continue;
      const row = this.categoryOf(e.data);
      const category = row && names.has(row) ? row : null;
      if (filter.category === 'none' ? category !== null : filter.category !== null && category !== filter.category) continue;
      const name = category ? (names.get(category) ?? null) : null;
      const haystack = `${e.data.note}\n${name ?? ''}`.toLowerCase();
      if (!words.every((w) => haystack.includes(w))) continue;
      rows.push({ id: rowId(e.target), amount: e.data.amount, day: e.data.day, note: e.data.note, category, categoryName: name, waiting: showWaiting && e.waiting });
    }
    return rows.sort((a, b) => b.day.localeCompare(a.day) || b.id.localeCompare(a.id));
  }
}

/** The sum of a month and what each category (and "none") added to it, largest first. */
export function summarize(rows: ExpenseRow[]): { total: number; byCategory: { category: string | null; name: string | null; cents: number }[] } {
  const sums = new Map<string | null, { name: string | null; cents: number }>();
  let total = 0;
  for (const r of rows) {
    total += r.amount;
    const sum = sums.get(r.category) ?? { name: r.categoryName, cents: 0 };
    sum.cents += r.amount;
    sums.set(r.category, sum);
  }
  const byCategory = [...sums.entries()].map(([category, s]) => ({ category, name: s.name, cents: s.cents }));
  return { total, byCategory: byCategory.sort((a, b) => b.cents - a.cents || (a.name ?? '').localeCompare(b.name ?? '')) };
}

// --- What this device remembers about a space ---

export interface Memory {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

const currencyKey = (space: Space) => `money-currency:${spaceKey(space)}`;
const SEEDED = 'money-seeded';

/** The currency this device last knew for a space; the euro when none. */
export async function cachedCurrency(space: Space, memory: Memory): Promise<string> {
  const value = await memory.getItem(currencyKey(space));
  return value && (CURRENCIES as readonly string[]).includes(value) ? value : DEFAULT_CURRENCY;
}

export const rememberCurrency = (space: Space, currency: string, memory: Memory): Promise<void> => memory.setItem(currencyKey(space), currency);

export async function loadSeeded(memory: Memory): Promise<Set<string>> {
  try {
    const parsed: unknown = JSON.parse((await memory.getItem(SEEDED)) ?? '[]');
    return new Set(Array.isArray(parsed) ? parsed.filter((p): p is string => typeof p === 'string') : []);
  } catch {
    return new Set();
  }
}

export const saveSeeded = (seeded: Set<string>, memory: Memory): Promise<void> => memory.setItem(SEEDED, JSON.stringify([...seeded]));
