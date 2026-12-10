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

export type Refusal = 'name' | 'amount' | 'day' | 'note' | 'category' | 'split';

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

/** How a household expense is shared; a percentage is in hundredths of a percent. */
export type Split = { kind: 'equal' } | { kind: 'alone' } | { kind: 'others' } | { kind: 'percent'; shares: { user: number; bp: number }[] };
export const FULL_BASIS_POINTS = 10_000;

export interface ExpenseFields {
  amount: number;
  day: string;
  note: string;
  /** The household member who paid; none in a personal space. */
  payer?: number | null;
  /** How it is shared; none means not shared. */
  split?: Split | null;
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
  payer: number | null;
  split: Split | null;
  waiting: boolean;
}

/** What a person typed for an expense. */
export interface ExpenseInput {
  amount: string;
  day: string;
  note: string;
  categoryRow: string | null;
  payer?: number | null;
  split?: Split | null;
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

  /** Who paid and how it is shared: only in a household, and percentages must add up to 100. */
  private people(space: Space, input: ExpenseInput): { payer: number | null; split: Split | null } | Refusal {
    if (space.kind === 'personal') return { payer: null, split: null };
    if (input.split && checkSplit(input.split) !== null) return 'split';
    return { payer: input.payer ?? null, split: input.split ?? null };
  }

  add(space: Space, input: ExpenseInput, key: string): Refusal | null {
    const checked = this.check(input.amount, input.day, input.note);
    if (typeof checked === 'string') return checked;
    const parts = this.categoryParts(space, input.categoryRow);
    if (typeof parts === 'string') return parts;
    const people = this.people(space, input);
    if (typeof people === 'string') return people;
    this.create({ key, space, amount: checked.amount, day: input.day, note: input.note.trim(), ...parts, ...people });
    return null;
  }

  edit(target: Target, input: ExpenseInput): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'category';
    const checked = this.check(input.amount, input.day, input.note);
    if (typeof checked === 'string') return checked;
    const parts = this.categoryParts(entry.data.space, input.categoryRow);
    if (typeof parts === 'string') return parts;
    const people = this.people(entry.data.space, input);
    if (typeof people === 'string') return people;
    this.change(target, { edit: { amount: checked.amount, day: input.day, note: input.note.trim(), ...parts, ...people } });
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
      rows.push({ id: rowId(e.target), amount: e.data.amount, day: e.data.day, note: e.data.note, category, categoryName: name, payer: e.data.payer ?? null, split: e.data.split ?? null, waiting: showWaiting && e.waiting });
    }
    return rows.sort((a, b) => b.day.localeCompare(a.day) || b.id.localeCompare(a.id));
  }

  /** Every expense of a space, in any month, for balances. */
  all(space: Space): { amount: number; payer: number | null; split: Split | null }[] {
    return this.entries()
      .filter((e) => sameSpace(e.data.space, space))
      .map((e) => ({ amount: e.data.amount, payer: e.data.payer ?? null, split: e.data.split ?? null }));
  }
}

// --- Budgets ---

export interface BudgetFields {
  amount: number;
  /** The server's id of the category, or the creation key of one made on this device; none for the budget of everything. */
  category?: number | null;
  categoryKey?: string | null;
}
export interface Budget extends Entity, BudgetFields {}
export interface CreateBudget extends Creation, BudgetFields {}
export type BudgetOp = { amount: number } | { delete: true };

const budgetDefinition = (categories: ExpenseCategories): Definition<Budget, CreateBudget, BudgetOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (budget, op) => ('amount' in op ? { ...budget, amount: op.amount } : null),
  createRequest: ({ key, space, amount, category, categoryKey }) => {
    const alias = categoryKey ? categories.aliasOf(categoryKey) : undefined;
    const id = alias !== undefined ? alias : category;
    return { method: 'POST', path: '/api/budgets', body: { key, space, amount, ...(id != null ? { category: id } : {}) } };
  },
  opRequest: (op, id) => ('amount' in op ? { method: 'PUT', path: `/api/budgets/${id}`, body: { amount: op.amount } } : { method: 'DELETE', path: `/api/budgets/${id}` }),
});

export interface BudgetRow {
  id: string;
  /** The row id of the category; null for the budget of everything. */
  category: string | null;
  name: string | null;
  amount: number;
  waiting: boolean;
}

export class Budgets extends Collection<Budget, CreateBudget, BudgetOp> {
  constructor(private readonly categories: ExpenseCategories) {
    super(budgetDefinition(categories));
  }

  /** A budget waits until the server has its category; if that was refused, the budget is dropped. */
  override next(): Pending<CreateBudget, BudgetOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const key = 'create' in pending ? pending.create.categoryKey : null;
      if (!key || this.categories.aliasOf(key) !== undefined) return pending;
      if (this.categories.hasCreate(key)) return null;
      this.refused();
    }
  }

  private categoryRow(b: BudgetFields): string | null {
    if (b.categoryKey) {
      const alias = this.categories.aliasOf(b.categoryKey);
      return alias !== undefined ? `s${alias}` : `l${b.categoryKey}`;
    }
    return b.category != null ? `s${b.category}` : null;
  }

  /** The budgets of a space. One whose category is gone is not shown: it goes with its category. */
  rows(space: Space, showWaiting: boolean): BudgetRow[] {
    const names = new Map(this.categories.inSpace(space).map((c) => [c.id, c.name]));
    const rows: BudgetRow[] = [];
    for (const e of this.entries()) {
      if (!sameSpace(e.data.space, space)) continue;
      const category = this.categoryRow(e.data);
      if (category !== null && !names.has(category)) continue;
      rows.push({ id: rowId(e.target), category, name: category === null ? null : (names.get(category) ?? null), amount: e.data.amount, waiting: showWaiting && e.waiting });
    }
    return rows.sort((a, b) => (a.category === null ? -1 : b.category === null ? 1 : (a.name ?? '').toLowerCase().localeCompare((b.name ?? '').toLowerCase())));
  }

  /** Sets the budget of a category, or of everything: changes the one there is, or makes it. */
  set(space: Space, categoryRow: string | null, amountText: string, key: string): Refusal | null {
    const amount = parseMoney(amountText);
    if (amount === null) return 'amount';
    const existing = this.rows(space, false).find((r) => r.category === categoryRow);
    if (existing) {
      const target = this.target(existing.id);
      if (target) this.change(target, { amount });
      return null;
    }
    let parts: Pick<BudgetFields, 'category' | 'categoryKey'> = { category: null, categoryKey: null };
    if (categoryRow !== null) {
      const found = this.categories.entries().find((e) => rowId(e.target) === categoryRow);
      if (!found || !sameSpace(found.data.space, space)) return 'category';
      parts = 'server' in found.target ? { category: found.target.server, categoryKey: null } : { category: null, categoryKey: found.target.local };
    }
    this.create({ key, space, amount, ...parts });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }
}

export type BudgetState = 'on_track' | 'nearly' | 'over';

/** How much of a budget is used: whole percent (not capped), what is left (negative when over), and a state: nearly from 80 %, over above 100 %. */
export function budgetStatus(spent: number, amount: number): { state: BudgetState; percent: number; left: number } {
  const state: BudgetState = spent > amount ? 'over' : spent * 5 >= amount * 4 ? 'nearly' : 'on_track';
  return { state, percent: Math.floor((spent * 100) / amount), left: amount - spent };
}

/** Each budget with what was spent in the month: from the expenses only. */
export function budgetLines(budgets: BudgetRow[], summary: ReturnType<typeof summarize>): (BudgetRow & { spent: number; state: BudgetState; percent: number; left: number })[] {
  return budgets.map((b) => {
    const spent = b.category === null ? summary.total : (summary.byCategory.find((c) => c.category === b.category)?.cents ?? 0);
    return { ...b, spent, ...budgetStatus(spent, b.amount) };
  });
}

// --- Shares and balances ---

/** The problem with a split, or null when it is well formed. */
export function checkSplit(split: Split): 'sum' | 'people' | null {
  if (split.kind !== 'percent') return null;
  const users = split.shares.map((s) => s.user);
  if (split.shares.length === 0 || split.shares.length > 50 || new Set(users).size !== users.length || split.shares.some((s) => !Number.isInteger(s.bp) || s.bp < 1)) return 'people';
  return split.shares.reduce((sum, s) => sum + s.bp, 0) === FULL_BASIS_POINTS ? null : 'sum';
}

/** Reads `33`, `33,33` or `33.5` as hundredths of a percent; null for anything else, or for zero. */
export function parsePercent(text: string): number | null {
  const m = text.trim().match(/^(\d{1,3})(?:[.,](\d{1,2}))?$/);
  if (!m) return null;
  const bp = Number(m[1]) * 100 + Number((m[2] ?? '').padEnd(2, '0') || '0');
  return bp >= 1 && bp <= FULL_BASIS_POINTS ? bp : null;
}

/** Cuts `amount` by `weights` so that the parts add up to it exactly: the cents left over go to the largest remainders, then to the lowest person. */
function divide(amount: number, weights: { user: number; weight: number }[]): Map<number, number> {
  const total = weights.reduce((sum, w) => sum + w.weight, 0);
  const parts = weights.map((w) => ({ user: w.user, cents: Math.floor((amount * w.weight) / total), rest: (amount * w.weight) % total }));
  let left = amount - parts.reduce((sum, p) => sum + p.cents, 0);
  for (const p of [...parts].sort((a, b) => b.rest - a.rest || a.user - b.user)) {
    if (left === 0) break;
    p.cents += 1;
    left -= 1;
  }
  return new Map(parts.map((p) => [p.user, p.cents]));
}

/**
 * What each person owes for one expense, in cents; the parts always add up to
 * `amount`. `members` are the people of the household. Not shared (no split)
 * and a split among nobody but the payer give all of it to the payer.
 */
export function shares(amount: number, payer: number, split: Split | null, members: number[]): Map<number, number> {
  const everyone = [...new Set([...members, payer])].sort((a, b) => a - b);
  let weights: { user: number; weight: number }[];
  if (split?.kind === 'equal') weights = everyone.map((user) => ({ user, weight: 1 }));
  else if (split?.kind === 'others') weights = everyone.filter((u) => u !== payer).map((user) => ({ user, weight: 1 }));
  else if (split?.kind === 'percent') weights = split.shares.map((s) => ({ user: s.user, weight: s.bp }));
  else weights = [];
  if (weights.length === 0) return new Map([[payer, amount]]);
  return divide(amount, weights);
}

/** What each person is owed (positive) or owes (negative), in cents, over all expenses; they add up to zero. */
export function balances(list: { amount: number; payer: number | null; split: Split | null }[], members: number[]): Map<number, number> {
  const net = new Map<number, number>(members.map((m) => [m, 0]));
  const add = (user: number, cents: number) => net.set(user, (net.get(user) ?? 0) + cents);
  for (const e of list) {
    if (e.payer === null) continue;
    add(e.payer, e.amount);
    for (const [user, cents] of shares(e.amount, e.payer, e.split, members)) add(user, -cents);
  }
  return net;
}

export interface Payment {
  from: number;
  to: number;
  cents: number;
}

/** Payments that bring every balance to zero: the one who owes most pays the one owed most, until nothing is left. At most one fewer than the people involved. */
export function settle(net: Map<number, number>): Payment[] {
  const owed = [...net].filter(([, c]) => c > 0).map(([user, cents]) => ({ user, cents }));
  const owing = [...net].filter(([, c]) => c < 0).map(([user, cents]) => ({ user, cents: -cents }));
  const order = (a: { user: number; cents: number }, b: { user: number; cents: number }) => b.cents - a.cents || a.user - b.user;
  const payments: Payment[] = [];
  while (owed.length > 0 && owing.length > 0) {
    owed.sort(order);
    owing.sort(order);
    const cents = Math.min(owed[0].cents, owing[0].cents);
    payments.push({ from: owing[0].user, to: owed[0].user, cents });
    owed[0].cents -= cents;
    owing[0].cents -= cents;
    if (owed[0].cents === 0) owed.shift();
    if (owing[0].cents === 0) owing.shift();
  }
  return payments;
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

/** What each person paid among `rows`, the most first. */
export function paidBy(rows: { amount: number; payer: number | null }[], people: number[]): { user: number; cents: number }[] {
  const sums = new Map<number, number>(people.map((p) => [p, 0]));
  for (const r of rows) if (r.payer !== null && sums.has(r.payer)) sums.set(r.payer, (sums.get(r.payer) ?? 0) + r.amount);
  return [...sums].map(([user, cents]) => ({ user, cents })).sort((a, b) => b.cents - a.cents || a.user - b.user);
}
