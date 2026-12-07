// Receipts typed in, and turned into expenses: one per category.
// Port of the receipt part of apps/server/src/protocol/money.rs.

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
import { ExpenseCategories, Expenses, MAX_AMOUNT_CENTS, MAX_CATEGORY_NAME_CHARS, parseMoney, stableKey, centsToInput, type Split } from './money';
import { isDay, isLine } from './text';

export const MAX_ITEMS = 200;

export type Refusal = 'shop' | 'amount' | 'day' | 'item' | 'category' | 'items' | 'mismatch' | 'done' | 'split' | 'gone' | 'unchecked';

/** Where a receipt that an AI reads from its photo is (#35). A typed or checked receipt has none. */
export type ReceiptRead = 'reading' | 'check' | 'failed';

/** `12,50` or `-1,00` (a discount) as signed whole cents; null for anything else or zero. */
export function parseSigned(text: string): number | null {
  const t = text.trim().replace(/^[−–]/, '-');
  if (t.startsWith('-')) {
    const cents = parseMoney(t.slice(1));
    return cents === null ? null : -cents;
  }
  return parseMoney(t);
}

/** A signed amount for an input field. */
export const signedToInput = (cents: number): string => (cents < 0 ? `-${centsToInput(-cents)}` : centsToInput(cents));

export interface ItemFields {
  name: string;
  amount: number;
  /** The server's id of the category, or the creation key of one made on this device. */
  category?: number | null;
  categoryKey?: string | null;
}

export interface ReceiptFields {
  shop: string;
  day: string;
  total: number;
  items: ItemFields[];
  photo?: number | null;
  converted: boolean;
  /** Only the server sets it; saving the receipt clears it. */
  read?: ReceiptRead | null;
}
export interface Receipt extends Entity, ReceiptFields {}
export interface CreateReceipt extends Creation, ReceiptFields {}
export type ReceiptOp = { edit: ReceiptFields } | { delete: true };

export interface ItemRow {
  name: string;
  amount: number;
  /** The row id of the category; null for none (or one that is gone). */
  category: string | null;
  categoryName: string | null;
}

export interface ReceiptRow {
  id: string;
  shop: string;
  day: string;
  total: number;
  items: ItemRow[];
  photo: number | null;
  converted: boolean;
  read: ReceiptRead | null;
  /** What the items add up to. */
  sum: number;
  /** The total less the items; zero when they add up. Only meaningful with items. */
  difference: number;
  waiting: boolean;
}

export interface ItemInput {
  name: string;
  amount: string;
  categoryRow: string | null;
}
export interface ReceiptInput {
  shop: string;
  day: string;
  total: string;
  items: ItemInput[];
  photo?: number | null;
}

const wire = (fields: ReceiptFields, categories: ExpenseCategories) => ({
  shop: fields.shop,
  day: fields.day,
  total: fields.total,
  converted: fields.converted,
  ...(fields.photo != null ? { photo: fields.photo } : {}),
  items: fields.items.map(({ name, amount, category, categoryKey }) => {
    const alias = categoryKey ? categories.aliasOf(categoryKey) : undefined;
    const id = alias !== undefined ? alias : category;
    return { name, amount, ...(id != null ? { category: id } : {}) };
  }),
});

const definition = (categories: ExpenseCategories): Definition<Receipt, CreateReceipt, ReceiptOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (receipt, op) => ('edit' in op ? { ...receipt, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/receipts', body: { ...wire(create, categories), space: create.space, key: create.key } }),
  opRequest: (op, id) => ('edit' in op ? { method: 'PUT', path: `/api/receipts/${id}`, body: wire(op.edit, categories) } : { method: 'DELETE', path: `/api/receipts/${id}` }),
});

export class Receipts extends Collection<Receipt, CreateReceipt, ReceiptOp> {
  constructor(private readonly categories: ExpenseCategories) {
    super(definition(categories));
  }

  /** A receipt waits until the server has the categories of its items; if one was refused, the receipt is dropped. */
  override next(): Pending<CreateReceipt, ReceiptOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const f = 'create' in pending ? pending.create : 'edit' in pending.op ? pending.op.edit : null;
      let wait = false;
      let dead = false;
      for (const item of f?.items ?? []) {
        const key = item.categoryKey;
        if (!key || this.categories.aliasOf(key) !== undefined) continue;
        if (this.categories.hasCreate(key)) wait = true;
        else dead = true;
      }
      if (dead) {
        this.refused();
        continue;
      }
      return wait ? null : pending;
    }
  }

  private categoryRow(i: ItemFields): string | null {
    if (i.categoryKey) {
      const alias = this.categories.aliasOf(i.categoryKey);
      return alias !== undefined ? `s${alias}` : `l${i.categoryKey}`;
    }
    return i.category != null ? `s${i.category}` : null;
  }

  private build(space: Space, input: ReceiptInput): Omit<ReceiptFields, 'converted'> | Refusal {
    const shop = input.shop.trim().replace(/\s+/g, ' ');
    if (!shop || !isLine(shop, MAX_CATEGORY_NAME_CHARS)) return 'shop';
    const total = parseMoney(input.total);
    if (total === null) return 'amount';
    if (!isDay(input.day)) return 'day';
    if (input.items.length > MAX_ITEMS) return 'items';
    const items: ItemFields[] = [];
    for (const i of input.items) {
      const name = i.name.trim().replace(/\s+/g, ' ');
      if (!name || !isLine(name, MAX_CATEGORY_NAME_CHARS)) return 'item';
      const amount = parseSigned(i.amount);
      if (amount === null || Math.abs(amount) > MAX_AMOUNT_CENTS) return 'amount';
      let parts: Pick<ItemFields, 'category' | 'categoryKey'> = { category: null, categoryKey: null };
      if (i.categoryRow !== null) {
        const found = this.categories.entries().find((e) => rowId(e.target) === i.categoryRow);
        if (!found || !sameSpace(found.data.space, space)) return 'category';
        parts = 'server' in found.target ? { category: found.target.server, categoryKey: null } : { category: null, categoryKey: found.target.local };
      }
      items.push({ name, amount, ...parts });
    }
    return { shop, day: input.day, total, items, photo: input.photo ?? null };
  }

  add(space: Space, input: ReceiptInput, key: string): Refusal | null {
    const fields = this.build(space, input);
    if (typeof fields === 'string') return fields;
    this.create({ key, space, ...fields, converted: false });
    return null;
  }

  edit(target: Target, input: ReceiptInput): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'gone';
    if (entry.data.converted) return 'done';
    const fields = this.build(entry.data.space, input);
    if (typeof fields === 'string') return fields;
    // Saving is checking: the state of a read receipt goes, here and on the server.
    this.change(target, { edit: { ...fields, converted: false, read: null } });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The receipt with the items' sum as its total, for when they do not add up. */
  useItemSum(target: Target): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'gone';
    if (entry.data.converted) return 'done';
    const sum = entry.data.items.reduce((s, i) => s + i.amount, 0);
    if (sum < 1 || sum > MAX_AMOUNT_CENTS) return 'amount';
    this.change(target, { edit: { ...entry.data, total: sum } });
    return null;
  }

  /** Attaches the photo, a document the server holds. */
  attachPhoto(target: Target, document: number): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'gone';
    if (entry.data.converted) return 'done';
    this.change(target, { edit: { ...entry.data, photo: document } });
    return null;
  }

  rows(space: Space, showWaiting: boolean): ReceiptRow[] {
    const names = new Map(this.categories.inSpace(space).map((c) => [c.id, c.name]));
    return this.entries()
      .filter((e) => sameSpace(e.data.space, space))
      .map((e) => {
        const sum = e.data.items.reduce((s, i) => s + i.amount, 0);
        return {
          id: rowId(e.target),
          shop: e.data.shop,
          day: e.data.day,
          total: e.data.total,
          items: e.data.items.map((i) => {
            const row = this.categoryRow(i);
            const category = row && names.has(row) ? row : null;
            return { name: i.name, amount: i.amount, category, categoryName: category ? (names.get(category) ?? null) : null };
          }),
          photo: e.data.photo ?? null,
          converted: e.data.converted,
          read: e.data.read ?? null,
          sum,
          difference: e.data.items.length > 0 ? e.data.total - sum : 0,
          waiting: showWaiting && e.waiting,
        };
      })
      .sort((a, b) => b.day.localeCompare(a.day) || b.id.localeCompare(a.id));
  }

  /**
   * Makes the expenses of a receipt: one per category (items without one go to
   * `fallback`), or one of the total when it has no items. The expenses get fixed keys,
   * so doing it twice, by a retry, makes them once. Refused when the items do not add up
   * to the total, when it is done already, or when a category would be less than nothing.
   */
  convert(row: string, who: { payer: number | null; split: Split | null; fallback: string | null }, expenses: Expenses): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === row);
    if (!entry) return 'gone';
    if (entry.data.converted) return 'done';
    // Nothing becomes an expense before a person has checked what the AI read.
    if (entry.data.read) return 'unchecked';
    const { items, total, day, shop, space } = { ...entry.data, space: entry.data.space };
    if (items.length > 0 && items.reduce((s, i) => s + i.amount, 0) !== total) return 'mismatch';
    const groups = new Map<string | null, number>();
    if (items.length === 0) groups.set(who.fallback, total);
    else {
      const known = new Set(this.categories.inSpace(space).map((c) => c.id));
      for (const i of items) {
        const own = this.categoryRow(i);
        const category = own && known.has(own) ? own : who.fallback;
        groups.set(category, (groups.get(category) ?? 0) + i.amount);
      }
    }
    if ([...groups.values()].some((cents) => cents < 1)) return 'amount';
    for (const [category, cents] of groups) {
      const refusal = expenses.add(
        space,
        { amount: centsToInput(cents), day, note: shop, categoryRow: category, payer: space.kind === 'household' ? who.payer : null, split: space.kind === 'household' ? who.split : null },
        stableKey(`receipt:${row}:${category ?? 'none'}`),
      );
      if (refusal) return refusal === 'split' ? 'split' : 'category';
    }
    this.change(entry.target, { edit: { ...entry.data, converted: true } });
    return null;
  }
}
