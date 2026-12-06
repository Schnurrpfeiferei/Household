// Bills that come back, and savings goals with their deposits.
// Port of the bill and savings parts of apps/server/src/protocol/money.rs.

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
import { ExpenseCategories, MAX_AMOUNT_CENTS, MAX_CATEGORY_NAME_CHARS, MAX_NOTE_CHARS, centsToInput, parseMoney, type Expenses, type Refusal as MoneyRefusal, type Split } from './money';
import { isDay, isLine } from './text';

export type Refusal = MoneyRefusal | 'date';

// --- Due days ---

export const REPEATS = ['once', 'weekly', 'monthly', 'quarterly', 'yearly'] as const;
export type Repeat = (typeof REPEATS)[number];

const daysIn = (year: number, month: number) => new Date(Date.UTC(year, month, 0)).getUTCDate();
const pad = (n: number, width = 2) => String(n).padStart(width, '0');

/**
 * The day after `due` for a bill that repeats, null for one that does not.
 * `anchor` is the day of the month the bill was first due on, so 31 January
 * moves to 28 February and then to 31 March.
 */
export function nextDue(due: string, anchor: number, repeat: Repeat): string | null {
  const [y, m, d] = due.split('-').map(Number);
  if (repeat === 'once') return null;
  if (repeat === 'weekly') {
    const date = new Date(Date.UTC(y, m - 1, d + 7));
    return `${pad(date.getUTCFullYear(), 4)}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`;
  }
  const months = repeat === 'monthly' ? 1 : repeat === 'quarterly' ? 3 : 12;
  const index = y * 12 + (m - 1) + months;
  const year = Math.floor(index / 12);
  const month = (index % 12) + 1;
  return `${pad(year, 4)}-${pad(month)}-${pad(Math.min(anchor, daysIn(year, month)))}`;
}

// --- Bills ---

export interface BillFields {
  name: string;
  amount: number;
  due: string;
  repeat: Repeat;
  /** The server's id of the category, or the creation key of one made on this device. */
  category?: number | null;
  categoryKey?: string | null;
}
export interface Bill extends Entity, BillFields {
  anchor?: number;
  lastPayer?: number | null;
  lastSplit?: Split | null;
}
export interface CreateBill extends Creation, BillFields {}
export interface Payment {
  key: string;
  day: string;
  payer: number | null;
  split: Split | null;
}
export type BillOp = { edit: BillFields } | { pay: Payment } | { delete: true };

export interface BillRow {
  id: string;
  name: string;
  amount: number;
  due: string;
  repeat: Repeat;
  /** The row id of the category, or null. */
  category: string | null;
  lastPayer: number | null;
  lastSplit: Split | null;
  waiting: boolean;
}

/** What the server calls them: `last_payer` and `last_split` are read back as camel case. */
export const fromServerBill = (raw: Record<string, unknown>): Record<string, unknown> => {
  const { last_payer, last_split, ...rest } = raw;
  return { ...rest, lastPayer: last_payer ?? null, lastSplit: last_split ?? null };
};

const anchorOf = (due: string) => Number(due.slice(8, 10));

const billWire = ({ categoryKey, category, name, amount, due, repeat }: BillFields, categories: ExpenseCategories) => {
  const alias = categoryKey ? categories.aliasOf(categoryKey) : undefined;
  const id = alias !== undefined ? alias : category;
  return { name, amount, due, repeat, ...(id != null ? { category: id } : {}) };
};

const billDefinition = (categories: ExpenseCategories): Definition<Bill, CreateBill, BillOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0, anchor: anchorOf(rest.due) }),
  apply: (bill, op) => {
    if ('edit' in op) return { ...bill, ...op.edit, anchor: anchorOf(op.edit.due) };
    if ('delete' in op) return null;
    const next = nextDue(bill.due, bill.anchor ?? anchorOf(bill.due), bill.repeat);
    return next === null ? null : { ...bill, due: next, lastPayer: op.pay.payer, lastSplit: op.pay.split };
  },
  createRequest: (create) => ({ method: 'POST', path: '/api/bills', body: { ...billWire(create, categories), space: create.space, key: create.key } }),
  opRequest: (op, id) => {
    if ('edit' in op) return { method: 'PUT', path: `/api/bills/${id}`, body: billWire(op.edit, categories) };
    if ('pay' in op) {
      const { key, day, payer, split } = op.pay;
      return { method: 'POST', path: `/api/bills/${id}/pay`, body: { key, day, ...(payer !== null ? { payer } : {}), ...(split !== null ? { split } : {}) } };
    }
    return { method: 'DELETE', path: `/api/bills/${id}` };
  },
});

export class Bills extends Collection<Bill, CreateBill, BillOp> {
  constructor(private readonly categories: ExpenseCategories) {
    super(billDefinition(categories));
  }

  /** A bill waits until the server has its category; if that was refused, the bill is dropped. */
  override next(): Pending<CreateBill, BillOp> | null {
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

  private categoryRow(b: BillFields): string | null {
    if (b.categoryKey) {
      const alias = this.categories.aliasOf(b.categoryKey);
      return alias !== undefined ? `s${alias}` : `l${b.categoryKey}`;
    }
    return b.category != null ? `s${b.category}` : null;
  }

  private parts(space: Space, row: string | null): Pick<BillFields, 'category' | 'categoryKey'> | Refusal {
    if (row === null) return { category: null, categoryKey: null };
    const found = this.categories.entries().find((e) => rowId(e.target) === row);
    if (!found || !sameSpace(found.data.space, space)) return 'category';
    return 'server' in found.target ? { category: found.target.server, categoryKey: null } : { category: null, categoryKey: found.target.local };
  }

  private check(input: BillInput): { amount: number; name: string } | Refusal {
    const name = input.name.trim().replace(/\s+/g, ' ');
    if (!name || !isLine(name, MAX_CATEGORY_NAME_CHARS)) return 'name';
    const amount = parseMoney(input.amount);
    if (amount === null) return 'amount';
    if (!isDay(input.due)) return 'day';
    if (!(REPEATS as readonly string[]).includes(input.repeat)) return 'note';
    return { amount, name };
  }

  add(space: Space, input: BillInput, key: string): Refusal | null {
    const checked = this.check(input);
    if (typeof checked === 'string') return checked;
    const parts = this.parts(space, input.categoryRow);
    if (typeof parts === 'string') return parts;
    this.create({ key, space, name: checked.name, amount: checked.amount, due: input.due, repeat: input.repeat as Repeat, ...parts });
    return null;
  }

  edit(target: Target, input: BillInput): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'category';
    const checked = this.check(input);
    if (typeof checked === 'string') return checked;
    const parts = this.parts(entry.data.space, input.categoryRow);
    if (typeof parts === 'string') return parts;
    this.change(target, { edit: { name: checked.name, amount: checked.amount, due: input.due, repeat: input.repeat as Repeat, ...parts } });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The bills of a space, the soonest due first. */
  rows(space: Space | null, showWaiting: boolean): BillRow[] {
    const names = space ? new Set(this.categories.inSpace(space).map((c) => c.id)) : null;
    return this.entries()
      .filter((e) => space === null || sameSpace(e.data.space, space))
      .map((e) => {
        const category = this.categoryRow(e.data);
        const known = category !== null && (names === null || names.has(category));
        return {
          id: rowId(e.target),
          name: e.data.name,
          amount: e.data.amount,
          due: e.data.due,
          repeat: e.data.repeat,
          category: known ? category : null,
          lastPayer: e.data.lastPayer ?? null,
          lastSplit: e.data.lastSplit ?? null,
          waiting: showWaiting && e.waiting,
        };
      })
      .sort((a, b) => a.due.localeCompare(b.due) || a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || a.id.localeCompare(b.id));
  }

  /**
   * Marks a bill paid: the expense (made now, so that it shows offline, under the
   * same key the server uses for it) and the next due day, or the end of a bill
   * that does not repeat. Paying makes one expense per key, however often it is sent.
   */
  pay(row: string, payment: Payment, expenses: Expenses): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === row);
    if (!entry) return 'category';
    if (!isDay(payment.day)) return 'day';
    if (payment.split && entry.data.space.kind === 'personal') return 'split';
    const found = this.rows(entry.data.space, false).find((r) => r.id === row);
    const refusal = expenses.add(
      entry.data.space,
      { amount: centsToInput(entry.data.amount), day: payment.day, note: entry.data.name, categoryRow: found?.category ?? null, payer: payment.payer, split: payment.split },
      payment.key,
    );
    if (refusal) return refusal;
    this.change(entry.target, { pay: payment });
    return null;
  }
}

export interface BillInput {
  name: string;
  amount: string;
  due: string;
  repeat: string;
  categoryRow: string | null;
}

/** Bills not paid by `today`, and those due on it, for Today. */
export function dueBills(rows: BillRow[], today: string): { overdue: BillRow[]; today: BillRow[] } {
  return { overdue: rows.filter((r) => r.due < today), today: rows.filter((r) => r.due === today) };
}

// --- Savings ---

export interface GoalFields {
  name: string;
  target: number;
  date?: string | null;
}
export interface Goal extends Entity, GoalFields {}
export interface CreateGoal extends Creation, GoalFields {}
export type GoalOp = { edit: GoalFields } | { delete: true };

const goalDefinition: Definition<Goal, CreateGoal, GoalOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (goal, op) => ('edit' in op ? { ...goal, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/saving-goals', body: create }),
  opRequest: (op, id) => ('edit' in op ? { method: 'PUT', path: `/api/saving-goals/${id}`, body: op.edit } : { method: 'DELETE', path: `/api/saving-goals/${id}` }),
};

export interface GoalInput {
  name: string;
  target: string;
  date: string;
}

export class SavingGoals extends Collection<Goal, CreateGoal, GoalOp> {
  constructor() {
    super(goalDefinition);
  }

  private check(input: GoalInput): GoalFields | Refusal {
    const name = input.name.trim().replace(/\s+/g, ' ');
    if (!name || !isLine(name, MAX_CATEGORY_NAME_CHARS)) return 'name';
    const target = parseMoney(input.target);
    if (target === null || target > MAX_AMOUNT_CENTS) return 'amount';
    const date = input.date.trim();
    if (date && !isDay(date)) return 'date';
    return { name, target, date: date || null };
  }

  add(space: Space, input: GoalInput, key: string): Refusal | null {
    const fields = this.check(input);
    if (typeof fields === 'string') return fields;
    this.create({ key, space, ...fields });
    return null;
  }

  edit(target: Target, input: GoalInput): Refusal | null {
    const fields = this.check(input);
    if (typeof fields === 'string') return fields;
    this.change(target, { edit: fields });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }
}

export interface EntryFields {
  /** The server's id of the goal, or the creation key of one made on this device. */
  goal?: number | null;
  goalKey?: string | null;
  /** Whole cents; negative for a withdrawal. */
  amount: number;
  day: string;
  note: string;
}
export interface Entry extends Entity, EntryFields {}
export interface CreateEntry extends Creation, EntryFields {}
export type EntryOp = { delete: true };

export interface EntryRow {
  id: string;
  /** The row id of the goal. */
  goal: string;
  amount: number;
  day: string;
  note: string;
  waiting: boolean;
}

const entryDefinition = (goals: SavingGoals): Definition<Entry, CreateEntry, EntryOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: () => null,
  createRequest: ({ key, space, goalKey, goal, amount, day, note }) => {
    const alias = goalKey ? goals.aliasOf(goalKey) : undefined;
    return { method: 'POST', path: '/api/saving-entries', body: { key, space, goal: alias !== undefined ? alias : goal, amount, day, note } };
  },
  opRequest: (_op, id) => ({ method: 'DELETE', path: `/api/saving-entries/${id}` }),
});

export class SavingEntries extends Collection<Entry, CreateEntry, EntryOp> {
  constructor(private readonly goals: SavingGoals) {
    super(entryDefinition(goals));
  }

  /** A deposit waits until the server has its goal; if that was refused, it is dropped. */
  override next(): Pending<CreateEntry, EntryOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const key = 'create' in pending ? pending.create.goalKey : null;
      if (!key || this.goals.aliasOf(key) !== undefined) return pending;
      if (this.goals.hasCreate(key)) return null;
      this.refused();
    }
  }

  private goalRow(e: EntryFields): string | null {
    if (e.goalKey) {
      const alias = this.goals.aliasOf(e.goalKey);
      return alias !== undefined ? `s${alias}` : `l${e.goalKey}`;
    }
    return e.goal != null ? `s${e.goal}` : null;
  }

  /** What a goal holds: deposits less withdrawals. */
  saved(goalRow: string): number {
    return this.rows(goalRow, false).reduce((sum, r) => sum + r.amount, 0);
  }

  /** A deposit (`sign` 1) or a withdrawal (`sign` -1); a withdrawal of more than the goal holds is refused. */
  add(space: Space, goalRow: string, sign: 1 | -1, amountText: string, day: string, note: string, key: string): Refusal | null {
    const goal = this.goals.entries().find((e) => rowId(e.target) === goalRow);
    if (!goal || !sameSpace(goal.data.space, space)) return 'category';
    const amount = parseMoney(amountText);
    if (amount === null) return 'amount';
    if (!isDay(day)) return 'day';
    const tidy = note.trim();
    if ([...tidy].length > MAX_NOTE_CHARS || /[\u0000-\u001f\u007f-\u009f]/.test(tidy)) return 'note';
    if (sign === -1 && amount > this.saved(goalRow)) return 'amount';
    const link = 'server' in goal.target ? { goal: goal.target.server, goalKey: null } : { goal: null, goalKey: goal.target.local };
    this.create({ key, space, amount: sign * amount, day, note: tidy, ...link });
    return null;
  }

  /** Removes an entry from the history; refused when less than nothing would remain. */
  remove(row: string): boolean {
    const entry = this.entries().find((e) => rowId(e.target) === row);
    const goal = entry ? this.goalRow(entry.data) : null;
    if (!entry || !goal || this.saved(goal) - entry.data.amount < 0) return false;
    this.change(entry.target, { delete: true });
    return true;
  }

  /** The history of a goal, newest first. */
  rows(goalRow: string, showWaiting: boolean): EntryRow[] {
    return this.entries()
      .filter((e) => this.goalRow(e.data) === goalRow)
      .map((e) => ({ id: rowId(e.target), goal: goalRow, amount: e.data.amount, day: e.data.day, note: e.data.note, waiting: showWaiting && e.waiting }))
      .sort((a, b) => b.day.localeCompare(a.day) || b.id.localeCompare(a.id));
  }
}

/** Whole calendar months from `today` to `date`, counting a started month only when its day has come; at least one. */
export function monthsLeft(today: string, date: string): number {
  const [y1, m1, d1] = today.split('-').map(Number);
  const [y2, m2, d2] = date.split('-').map(Number);
  const months = (y2 - y1) * 12 + (m2 - m1) - (d2 < d1 ? 1 : 0);
  return Math.max(1, months);
}

/** How far a goal is: what is saved, the share of the target, and the amount to put aside each month, rounded up, when it has a day. */
export function progress(target: number, saved: number, date: string | null | undefined, today: string): { saved: number; percent: number; left: number; monthly: number | null; reached: boolean } {
  const left = Math.max(0, target - saved);
  const monthly = date && left > 0 ? Math.ceil(left / monthsLeft(today, date)) : null;
  return { saved, percent: Math.min(100, Math.floor((Math.max(0, saved) * 100) / target)), left, monthly, reached: saved >= target };
}
