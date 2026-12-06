// Shopping lists: several per space, items that can be ticked into the basket.
// Port of apps/server/src/protocol/shopping.rs.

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
import { UNITS } from './recipes';
import { isLine } from './text';

export const MAX_NAME_CHARS = 200;
export const MAX_AMOUNT = 1_000_000;

export type Refusal = 'name' | 'amount' | 'unit' | 'list';

export const roundAmount = (amount: number): number => Math.round(amount * 10_000) / 10_000;

// --- Lists ---

export interface ShoppingList extends Entity {
  name: string;
  /** The server tells who may delete: who made it, or owns the household. A list made here may be deleted by its maker. */
  can_delete?: boolean;
}
export interface CreateShoppingList extends Creation {
  name: string;
}
export type ListOp = { rename: string } | { delete: true };

const listDefinition: Definition<ShoppingList, CreateShoppingList, ListOp> = {
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0, can_delete: true }),
  apply: (list, op) => ('rename' in op ? { ...list, name: op.rename } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/shopping-lists', body: create }),
  opRequest: (op, id) =>
    'rename' in op
      ? { method: 'PUT', path: `/api/shopping-lists/${id}`, body: { name: op.rename } }
      : { method: 'DELETE', path: `/api/shopping-lists/${id}` },
};

export class ShoppingLists extends Collection<ShoppingList, CreateShoppingList, ListOp> {
  constructor() {
    super(listDefinition);
  }

  add(space: Space, name: string, key: string): Refusal | null {
    const tidy = name.trim();
    if (!tidy || !isLine(tidy, MAX_NAME_CHARS)) return 'name';
    this.create({ key, space, name: tidy });
    return null;
  }

  rename(target: Target, name: string): Refusal | null {
    const tidy = name.trim();
    if (!tidy || !isLine(tidy, MAX_NAME_CHARS)) return 'name';
    this.change(target, { rename: tidy });
    return null;
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** The lists of `space` by name. */
  inSpace(space: Space): { id: string; name: string; canDelete: boolean; waiting: boolean }[] {
    return this.entries()
      .filter((e) => sameSpace(e.data.space, space))
      .sort((a, b) => a.data.name.toLowerCase().localeCompare(b.data.name.toLowerCase()) || a.order - b.order)
      .map((e) => ({ id: rowId(e.target), name: e.data.name, canDelete: e.data.can_delete !== false, waiting: e.waiting }));
  }
}

// --- Items ---

export interface ItemFields {
  name: string;
  amount?: number | null;
  unit?: string | null;
  ticked: boolean;
  /** The shop (supermarket chain) the item was moved to; none on the default list. */
  shop?: string | null;
  /** The server's id of the list, when it has one. */
  list?: number | null;
  /** The creation key of a list made on this device that the server has not seen yet. */
  listKey?: string | null;
}
export interface ShoppingItem extends Entity, ItemFields {}
export interface CreateShoppingItem extends Creation, ItemFields {}
export type ItemOp = { edit: ItemFields } | { delete: true };

/** Trims and checks an item: the tidy fields, or what is wrong. */
export function tidy(fields: ItemFields): { fields: ItemFields } | { refusal: Refusal } {
  const name = fields.name.trim();
  if (!name || !isLine(name, MAX_NAME_CHARS)) return { refusal: 'name' };
  let amount = fields.amount ?? null;
  if (amount !== null) {
    if (!Number.isFinite(amount) || amount <= 0 || amount > MAX_AMOUNT) return { refusal: 'amount' };
    amount = roundAmount(amount);
    if (amount === 0) return { refusal: 'amount' };
  }
  const unit = fields.unit?.trim() || null;
  if (unit !== null && (amount === null || !UNITS.includes(unit))) return { refusal: 'unit' };
  return { fields: { ...fields, name, amount, unit, shop: fields.shop?.trim() || null } };
}

/** The name with case and white space ignored, which is how lines are compared. */
export const mergeName = (name: string): string => name.replace(/\s+/gu, '').toLowerCase();

/**
 * Whether `b` is added to the line `a` instead of becoming a line of its own:
 * same name (ignoring case and spaces), same unit, neither ticked, and both or
 * neither with an amount, and neither moved to a shop. Same rule as the
 * server's `merges_with`.
 */
export function mergesWith(a: ItemFields, b: ItemFields): boolean {
  return (
    !(a.shop ?? null) &&
    !(b.shop ?? null) &&
    !a.ticked &&
    !b.ticked &&
    mergeName(a.name) === mergeName(b.name) &&
    (a.unit ?? null) === (b.unit ?? null) &&
    ((a.amount ?? null) === null) === ((b.amount ?? null) === null)
  );
}

export interface ItemRow {
  id: string;
  name: string;
  amount: number | null;
  unit: string | null;
  ticked: boolean;
  shop: string | null;
  waiting: boolean;
}

/** The body the server reads: the list is the server's id, never a local key. */
function wire({ listKey, list, ...rest }: ItemFields, lists: ShoppingLists, space: Space) {
  const id = listKey ? lists.aliasOf(listKey) : undefined;
  return { ...rest, space, ...(id !== undefined ? { list: id } : list != null ? { list } : {}) };
}

const itemDefinition = (lists: ShoppingLists): Definition<ShoppingItem, CreateShoppingItem, ItemOp> => ({
  fromCreate: ({ key: _key, ...rest }) => ({ ...rest, id: 0, version: 0 }),
  apply: (item, op) => ('edit' in op ? { ...item, ...op.edit } : null),
  createRequest: (create) => ({ method: 'POST', path: '/api/shopping-items', body: { ...wire(create, lists, create.space), key: create.key } }),
  opRequest: (op, id) =>
    'edit' in op
      ? { method: 'PUT', path: `/api/shopping-items/${id}`, body: wire(op.edit, lists, { kind: 'personal' }) }
      : { method: 'DELETE', path: `/api/shopping-items/${id}` },
});

export class ShoppingItems extends Collection<ShoppingItem, CreateShoppingItem, ItemOp> {
  constructor(private readonly lists: ShoppingLists) {
    super(itemDefinition(lists));
  }

  /** An item for a list made here waits until the server has that list; if it was refused, the item is dropped. */
  override next(): Pending<CreateShoppingItem, ItemOp> | null {
    for (;;) {
      const pending = super.next();
      if (!pending) return null;
      const fields = 'create' in pending ? pending.create : 'edit' in pending.op ? pending.op.edit : null;
      const key = fields?.listKey;
      if (!key || this.lists.aliasOf(key) !== undefined) return pending;
      if (this.lists.hasCreate(key)) return null;
      this.refused();
    }
  }

  /** The row id of the list an item is on, as `ShoppingLists` rows spell it. */
  private listOf(item: ItemFields): string | null {
    if (item.listKey) {
      const id = this.lists.aliasOf(item.listKey);
      return id !== undefined ? `s${id}` : `l${item.listKey}`;
    }
    return item.list != null ? `s${item.list}` : null;
  }

  private listFields(row: string, space: Space): Pick<ItemFields, 'list' | 'listKey'> | null {
    const entry = this.lists.entries().find((e) => rowId(e.target) === row);
    if (!entry || !sameSpace(entry.data.space, space)) return null;
    return 'server' in entry.target ? { list: entry.target.server, listKey: null } : { list: null, listKey: entry.target.local };
  }

  /**
   * Puts an item on a list (`list` is a row id of `ShoppingLists`). An open
   * line of the same name and unit takes the amount instead, so nothing is
   * written twice.
   */
  add(space: Space, list: string, fields: Pick<ItemFields, 'name' | 'amount' | 'unit'>, key: string): Refusal | null {
    const where = this.listFields(list, space);
    if (!where) return 'list';
    const result = tidy({ ...fields, ticked: false, ...where });
    if ('refusal' in result) return result.refusal;
    const line = this.entries().find((e) => this.listOf(e.data) === list && mergesWith(e.data, result.fields));
    if (line) {
      const sum = line.data.amount != null && result.fields.amount != null ? roundAmount(line.data.amount + result.fields.amount) : null;
      this.change(line.target, { edit: { ...line.data, amount: sum ?? line.data.amount ?? null } });
    } else this.create({ key, space, ...result.fields });
    return null;
  }

  /** Changes a line's name, amount and unit. */
  edit(target: Target, fields: Pick<ItemFields, 'name' | 'amount' | 'unit'>): Refusal | null {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (!entry) return 'list';
    const result = tidy({ ...entry.data, ...fields });
    if ('refusal' in result) return result.refusal;
    this.change(target, { edit: result.fields });
    return null;
  }

  /** Puts a line in the basket, or takes it out. */
  tick(target: Target, ticked: boolean): void {
    const entry = this.entries().find((e) => rowId(e.target) === rowId(target));
    if (entry) this.change(target, { edit: { ...entry.data, ticked } });
  }

  remove(target: Target): void {
    this.change(target, { delete: true });
  }

  /** Moves lines to a shop, or back to the default list with `null`. */
  move(rows: string[], shop: string | null): void {
    for (const row of rows) {
      const entry = this.entries().find((e) => rowId(e.target) === row);
      if (entry && (entry.data.shop ?? null) !== shop) this.change(entry.target, { edit: { ...entry.data, shop } });
    }
  }

  /** The shops that have lines on a list, by identifier. */
  shopsOn(list: string): string[] {
    return [...new Set(this.onList(list).map((e) => e.data.shop ?? null).filter((s): s is string => s !== null))].sort();
  }

  /** Takes every ticked line off a list. */
  clearTicked(list: string): number {
    const ticked = this.entries().filter((e) => this.listOf(e.data) === list && e.data.ticked);
    ticked.forEach((e) => this.change(e.target, { delete: true }));
    return ticked.length;
  }

  private onList(list: string) {
    const known = new Set(this.lists.entries().map((e) => rowId(e.target)));
    return known.has(list) ? this.entries().filter((e) => this.listOf(e.data) === list) : [];
  }

  /** The lines of a list: open ones by name, then those in the basket. */
  lines(list: string, showWaiting: boolean): ItemRow[] {
    return this.onList(list)
      .sort(
        (a, b) =>
          Number(a.data.ticked) - Number(b.data.ticked) ||
          a.data.name.toLowerCase().localeCompare(b.data.name.toLowerCase()) ||
          a.order - b.order,
      )
      .map((e) => ({
        id: rowId(e.target),
        name: e.data.name,
        amount: e.data.amount ?? null,
        unit: e.data.unit ?? null,
        ticked: e.data.ticked,
        shop: e.data.shop ?? null,
        waiting: showWaiting && e.waiting,
      }));
  }

  /** How many lines of a list are not ticked. */
  open(list: string): number {
    return this.onList(list).filter((e) => !e.data.ticked).length;
  }

  /** Lists of any space that still have open lines, for the Today screen. */
  withOpen(): { id: string; name: string; space: Space; open: number }[] {
    return this.lists
      .entries()
      .map((e) => ({ id: rowId(e.target), name: e.data.name, space: e.data.space, open: this.open(rowId(e.target)) }))
      .filter((l) => l.open > 0)
      .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  }
}

// --- Recipes onto a list (needs a connection) ---

export type AddRecipeResult = 'offline' | 'waiting' | 'failed' | { added: number; merged: number; skipped: string[] };

/**
 * Asks the server to put a recipe's ingredients on a list, merged there so
 * that two people adding at once both count. Both must already be known to the
 * server, and the device must be online.
 */
export async function addRecipe(
  args: { list: number | null; recipe: number | null; servings: number | null; offline: boolean; language: string },
  send: (path: string, body: unknown) => Promise<{ added: number; merged: number; skipped?: string[] }>,
): Promise<AddRecipeResult> {
  if (args.offline) return 'offline';
  if (args.list === null || args.recipe === null) return 'waiting';
  try {
    const done = await send(`/api/shopping-lists/${args.list}/recipe`, {
      recipe: args.recipe,
      language: args.language,
      ...(args.servings != null ? { servings: args.servings } : {}),
    });
    return { added: done.added, merged: done.merged, skipped: done.skipped ?? [] };
  } catch {
    return 'failed';
  }
}
